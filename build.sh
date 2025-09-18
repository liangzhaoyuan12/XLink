#!/bin/bash

# 多平台交叉编译脚本（使用 cross）
# 用法: ./build.sh [--release]

# 目标平台列表
TARGETS=(
    "aarch64-apple-darwin"
    "aarch64-pc-windows-gnullvm"
    "i686-unknown-linux-gnu"
    "riscv64gc-unknown-linux-gnu"
    "x86_64-apple-darwin"
    "x86_64-pc-windows-gnu"
    "x86_64-unknown-linux-gnu"
)

# 构建参数
BUILD_MODE=""
if [[ "$1" == "--release" ]]; then
    BUILD_MODE="--release"
    echo "构建 Release 版本"
else
    echo "构建 Debug 版本"
fi

# 检查 cross 是否安装
if ! command -v cross &> /dev/null; then
    echo "❌ 未找到 cross，请先安装：cargo install cross"
    exit 1
fi

# 构建
FAILED_TARGETS=()
echo "开始使用 cross 构建..."
for target in "${TARGETS[@]}"; do
    echo ""
    echo "=== 构建目标: $target ==="
    cross build $BUILD_MODE --target "$target"
    
    if [ $? -eq 0 ]; then
        echo "✅ 成功构建: $target"
    else
        echo "❌ 构建失败: $target"
        FAILED_TARGETS+=("$target")
    fi
done

# 构建结果
echo ""
echo "=== 构建结果 ==="
if [ ${#FAILED_TARGETS[@]} -eq 0 ]; then
    echo "🎉 所有目标平台构建成功!"
else
    echo "⚠️ 以下目标平台构建失败:"
    for target in "${FAILED_TARGETS[@]}"; do
        echo "  - $target"
    done
    exit 1
fi

# 可执行文件位置提示
echo ""
echo "构建完成的可执行文件位于:"
for target in "${TARGETS[@]}"; do
    echo "  target/$target/$([ "$BUILD_MODE" == "--release" ] && echo "release" || echo "debug")/"
done
