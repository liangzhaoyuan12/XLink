#!/usr/bin/env bash
# ============================================================
# XLink 打包脚本（单二进制 xlink）
# 打包格式：deb / rpm / arch / tar.gz
# 从 Cargo.toml 自动读取项目信息
# ============================================================
set -euo pipefail

RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'; NC='\033[0m'
info()  { echo -e "${GREEN}[INFO]${NC} $*"; }
warn()  { echo -e "${YELLOW}[WARN]${NC} $*"; }
error() { echo -e "${RED}[ERROR]${NC} $*"; exit 1; }

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

# ---------- 从 Cargo.toml 读取项目信息 ----------
PKG_NAME="$(grep '^name' Cargo.toml | head -1 | grep -oP '"\K[^"]+')"
PKG_VERSION="$(grep '^version' Cargo.toml | head -1 | grep -oP '"\K[^"]+')"
PKG_LICENSE="$(grep -oP '^(license|licence)\s*=\s*"\K[^"]+' Cargo.toml | head -1)"
PKG_DESC="XLink - Xbox Remote Streaming Client"
PKG_AUTHORS_RAW="$(grep '^authors' Cargo.toml)"
MAINTAINER="$(echo "$PKG_AUTHORS_RAW" | grep -oP '\["\K[^<]+' | head -1 | xargs)"
MAINTAINER_EMAIL="$(echo "$PKG_AUTHORS_RAW" | grep -oP '<\K[^>]+')"

info "项目: ${PKG_NAME} v${PKG_VERSION}"
info "作者: ${MAINTAINER} <${MAINTAINER_EMAIL}>"

# ---------- 自动检测当前系统架构 ----------
ARCH="$(uname -m)"
case "$ARCH" in
    x86_64|amd64)     DEB_ARCH="amd64";     RPM_ARCH="x86_64";     PAC_ARCH="x86_64"     ;;
    aarch64|arm64)    DEB_ARCH="arm64";     RPM_ARCH="aarch64";    PAC_ARCH="aarch64"    ;;
    riscv64)          DEB_ARCH="riscv64";   RPM_ARCH="riscv64";    PAC_ARCH="riscv64gc"  ;;
    loongarch64)      DEB_ARCH="loong64";   RPM_ARCH="loongarch64"; PAC_ARCH="loong64"   ;;
    *)                error "不支持的架构: $ARCH" ;;
esac
info "架构: ${ARCH} → deb=${DEB_ARCH} rpm=${RPM_ARCH} arch=${PAC_ARCH}"

BUILD_DIR="${SCRIPT_DIR}/target/release"
PKG_DIR="${SCRIPT_DIR}/target/package"
PREFIX="/opt/xlink"

# ---------- systemd service 文件 ----------
gen_service() {
    mkdir -p "$(dirname "$1")"
    cat > "$1" << EOF
[Unit]
Description=${PKG_DESC} Backend Service
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
WorkingDirectory=${PREFIX}
ExecStart=${PREFIX}/xlink
Restart=on-failure
RestartSec=5
Environment=RUST_LOG=info,xlink=debug
Environment=SDL_NO_SIGNAL_HANDLERS=1
# 停止时使用 SIGTERM，程序内部已监听该信号并优雅退出
KillSignal=SIGTERM
KillMode=mixed
TimeoutStopSec=15
TimeoutStartSec=30
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=multi-user.target
EOF
}

# ---------- 编译 ----------
build_release() {
    info "编译 release..."
    cargo build --release 2>&1 || error "编译失败"
    [ -f "${BUILD_DIR}/xlink" ] || error "二进制未生成: ${BUILD_DIR}/xlink"
    info "编译完成: ${BUILD_DIR}/xlink"
}

# ---------- 1. DEB ----------
build_deb() {
    info "===== DEB ====="
    local root="${PKG_DIR}/deb"
    rm -rf "$root"
    mkdir -p "${root}${PREFIX}/static"
    mkdir -p "${root}/etc/systemd/system"

    cp "${BUILD_DIR}/xlink" "${root}${PREFIX}/xlink"
    chmod 755 "${root}${PREFIX}/xlink"
    cp -r static/* "${root}${PREFIX}/static/"
    gen_service "${root}/etc/systemd/system/xlink.service"

    mkdir -p "${root}/DEBIAN"
    cat > "${root}/DEBIAN/control" << EOF
Package: ${PKG_NAME}
Version: ${PKG_VERSION}
Architecture: ${DEB_ARCH}
Maintainer: ${MAINTAINER} <${MAINTAINER_EMAIL}>
Description: ${PKG_DESC}
Depends: libsqlite3-0, ffmpeg
Section: games
Priority: optional
EOF

    cat > "${root}/DEBIAN/postinst" << 'SCRIPT'
#!/bin/bash
set -e
systemctl daemon-reload || true
systemctl enable xlink.service || true
echo "XLink 已安装。使用 'systemctl start xlink' 启动。"
SCRIPT
    chmod 755 "${root}/DEBIAN/postinst"

    cat > "${root}/DEBIAN/prerm" << 'SCRIPT'
#!/bin/bash
set -e
systemctl stop xlink.service 2>/dev/null || true
systemctl disable xlink.service 2>/dev/null || true
SCRIPT
    chmod 755 "${root}/DEBIAN/prerm"

    cat > "${root}/DEBIAN/postrm" << 'SCRIPT'
#!/bin/bash
set -e
case "$1" in
    remove|purge)
        rm -rf /opt/xlink
        systemctl daemon-reload || true
        ;;
esac
SCRIPT
    chmod 755 "${root}/DEBIAN/postrm"

    local deb="${PKG_DIR}/${PKG_NAME}_${PKG_VERSION}_${DEB_ARCH}.deb"
    dpkg-deb --build "$root" "$deb" 2>&1
    info "DEB: ${deb}"
}

# ---------- 2. RPM ----------
build_rpm() {
    info "===== RPM ====="
    local top="${PKG_DIR}/rpm_build"
    rm -rf "$top"
    mkdir -p "${top}"/{BUILD,RPMS,SOURCES,SPECS,SRPMS}

    cp "${BUILD_DIR}/xlink" "${top}/SOURCES/"
    tar -cf "${top}/SOURCES/static.tar" static/

    cat > "${top}/SPECS/${PKG_NAME}.spec" << EOF
Name:           ${PKG_NAME}
Version:        ${PKG_VERSION}
Release:        1%{?dist}
Summary:        ${PKG_DESC}
License:        ${PKG_LICENSE}
URL:            https://github.com/liangzhaoyuan12/XLink
BuildRequires:  gcc
Requires:       sqlite-libs ffmpeg

%description
${PKG_DESC}

%install
mkdir -p %{buildroot}${PREFIX}/static
mkdir -p %{buildroot}/etc/systemd/system
install -Dm755 %{_sourcedir}/xlink %{buildroot}${PREFIX}/xlink
tar -xf %{_sourcedir}/static.tar -C %{buildroot}${PREFIX}/
cat > %{buildroot}/etc/systemd/system/xlink.service << SVC
[Unit]
Description=${PKG_DESC} Backend Service
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
WorkingDirectory=${PREFIX}
ExecStart=${PREFIX}/xlink
Restart=on-failure
RestartSec=5
Environment=RUST_LOG=info,xlink=debug
Environment=SDL_NO_SIGNAL_HANDLERS=1
# 停止时使用 SIGTERM，程序内部已监听该信号并优雅退出
KillSignal=SIGTERM
KillMode=mixed
TimeoutStopSec=15
TimeoutStartSec=30
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=multi-user.target
SVC

%post
systemctl daemon-reload || true
systemctl enable xlink.service || true

%preun
systemctl stop xlink.service 2>/dev/null || true
systemctl disable xlink.service 2>/dev/null || true

%postun
systemctl daemon-reload || true

%files
%attr(755, root, root) ${PREFIX}/xlink
%dir ${PREFIX}/static
${PREFIX}/static/*
/etc/systemd/system/xlink.service
EOF

    rpmbuild -bb "${top}/SPECS/${PKG_NAME}.spec" --define "_topdir ${top}" --nodeps 2>&1 || { warn "RPM 失败"; return 1; }

    local rpm
    rpm="$(find "${top}/RPMS" -name "*.rpm" 2>/dev/null | head -1)"
    if [ -n "$rpm" ]; then
        cp "$rpm" "${PKG_DIR}/"
        info "RPM: ${rpm}"
    fi
}

# ---------- 3. Arch ----------
build_arch() {
    info "===== Arch ====="
    local dir="${PKG_DIR}/arch"
    rm -rf "$dir"
    mkdir -p "$dir/local"

    cp "${BUILD_DIR}/xlink" "$dir/"
    tar -cf "$dir/static.tar" static/
    gen_service "$dir/xlink.service"

    cat > "${dir}/PKGBUILD" << 'BUILDEOF'
# Maintainer: %(MAINTAINER)s <%(EMAIL)s>
pkgname=%(NAME)s
pkgver=%(VER)s
pkgrel=1
pkgdesc="%(DESC)s"
arch=('%(ARCH)s')
license=('%(LIC)s')
depends=('sqlite' 'ffmpeg')
options=('!strip')

source=('local/xlink' 'local/static.tar' 'local/xlink.service')
sha256sums=('SKIP' 'SKIP' 'SKIP')

package() {
    install -Dm755 xlink "$pkgdir/opt/xlink/xlink"
    tar -xf static.tar -C "$pkgdir/opt/xlink/"
    install -Dm644 xlink.service "$pkgdir/etc/systemd/system/xlink.service"
}
BUILDEOF

    sed -i \
        -e "s|%(MAINTAINER)s|${MAINTAINER}|g" \
        -e "s|%(EMAIL)s|${MAINTAINER_EMAIL}|g" \
        -e "s|%(NAME)s|${PKG_NAME}|g" \
        -e "s|%(VER)s|${PKG_VERSION}|g" \
        -e "s|%(DESC)s|${PKG_DESC}|g" \
        -e "s|%(ARCH)s|${PAC_ARCH}|g" \
        -e "s|%(LIC)s|${PKG_LICENSE}|g" \
        "${dir}/PKGBUILD"

    ln -sf "$dir/xlink" "$dir/local/xlink"
    ln -sf "$dir/static.tar" "$dir/local/static.tar"
    ln -sf "$dir/xlink.service" "$dir/local/xlink.service"

    if ! command -v makepkg &>/dev/null; then
        warn "无 makepkg，仅生成 PKGBUILD"
        info "在 Arch 上: cd ${dir} && makepkg -sfc --noconfirm"
        return 0
    fi

    (cd "$dir" && makepkg -sfc --noconfirm --nocheck --nodeps 2>&1) || { warn "Arch 打包失败"; return 1; }

    local pkg
    pkg="$(find "$dir" -name "*.pkg.tar.*" 2>/dev/null | head -1)"
    [ -n "$pkg" ] && { cp "$pkg" "${PKG_DIR}/"; info "Arch: ${pkg}"; }
}

# ---------- 4. tar.gz ----------
build_tarball() {
    info "===== tar.gz ====="
    local staging="${PKG_DIR}/${PKG_NAME}-${PKG_VERSION}-${ARCH}"
    mkdir -p "$staging"
    cp "${BUILD_DIR}/xlink" "$staging/"
    cp -r static "$staging/"
    gen_service "$staging/xlink.service"

    cat > "$staging/INSTALL.md" << EOF
# XLink ${PKG_VERSION} 安装说明

## 文件
- xlink: 主程序（后端 + GUI）
- static/: 前端页面资源
- xlink.service: systemd 服务文件

## 安装
1. sudo cp xlink /usr/local/bin/
2. sudo cp -r static /usr/local/share/xlink/
3. sudo cp xlink.service /etc/systemd/system/
4. sudo systemctl daemon-reload && sudo systemctl enable xlink
5. sudo systemctl start xlink

## 启动
- 后端: sudo systemctl start xlink
- 网页: 浏览器打开 http://localhost:3200
EOF

    local tar="${PKG_DIR}/${PKG_NAME}-${PKG_VERSION}-${ARCH}.tar.gz"
    tar -czf "$tar" -C "${PKG_DIR}" "${PKG_NAME}-${PKG_VERSION}-${ARCH}"
    info "tar.gz: ${tar}"
}

# ---------- 主流程 ----------
main() {
    local target="${1:-all}"
    case "$target" in
        deb)      build_release; build_deb ;;
        rpm)      build_release; build_rpm ;;
        arch)     build_release; build_arch ;;
        tarball)  build_release; build_tarball ;;
        all)
            build_release; build_deb; build_rpm; build_arch; build_tarball ;;
        *)  error "用法: $0 [deb|rpm|arch|tarball|all]" ;;
    esac

    info "===== 完成 ====="
    ls -lh "${PKG_DIR}"/*.{deb,rpm,tar.gz,pkg.tar.*} 2>/dev/null || true
}

main "$@"
