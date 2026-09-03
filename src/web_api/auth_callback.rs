use axum::extract::Query;
use serde::Deserialize;
use tracing::{info, error};
use crate::db::db_insert::db_insert;

#[derive(Debug, Deserialize)]
pub struct AuthCallback {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
    pub error_description: Option<String>,
}

fn html_page(title: &str, heading: &str, message: &str, btn_text: &str, btn_url: &str, color: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html><head><meta charset="UTF-8"><title>{title}</title>
<style>
body{{font-family:sans-serif;display:flex;justify-content:center;align-items:center;height:100vh;margin:0;background:#f5f5f5;}}
.box{{background:white;padding:40px;border-radius:12px;box-shadow:0 4px 20px rgba(0,0,0,0.1);text-align:center;max-width:400px;}}
h2{{color:{color};margin-bottom:10px;}}p{{color:#666;}}
.btn{{display:inline-block;margin-top:20px;padding:10px 24px;background:#667eea;color:white;border:none;border-radius:8px;cursor:pointer;font-size:14px;text-decoration:none;}}
.spinner{{width:40px;height:40px;border:4px solid #f3f3f3;border-top:4px solid #667eea;border-radius:50%;animation:spin 1s linear infinite;margin:20px auto;}}
@keyframes spin{{to{{transform:rotate(360deg)}}}}
</style></head>
<body><div class="box"><div class="spinner"></div><h2>{heading}</h2><p>{message}</p>
<a class="btn" href="{btn_url}">{btn_text}</a></div></body></html>"#,
        title = title, heading = heading, message = message,
        btn_text = btn_text, btn_url = btn_url, color = color
    )
}

pub async fn auth_callback(Query(params): Query<AuthCallback>) -> String {
    if let Some(err) = &params.error {
        error!(error = %err, description = ?params.error_description, "auth_callback: 微软登录失败");
        return html_page("登录失败", "❌ 登录失败", "微软账号登录未完成或被取消", "返回重试", "/sisu-login", "#e74c3c");
    }

    match (&params.code, &params.state) {
        (Some(code), Some(state)) => {
            info!(code = %code, state = %state, "auth_callback: 收到微软登录回调");
            if let Err(e) = db_insert("sisu_code", code).await {
                error!(error = %e, "auth_callback: 保存 sisu_code 失败");
            }
            if let Err(e) = db_insert("sisu_state", state).await {
                error!(error = %e, "auth_callback: 保存 sisu_state 失败");
            }
            info!("auth_callback: 登录凭证已保存，跳转首页");
            // 返回一个自动跳转的页面
            format!(
                r#"<!DOCTYPE html>
<html><head><meta charset="UTF-8"><title>登录成功</title>
<style>
body{{font-family:sans-serif;display:flex;justify-content:center;align-items:center;height:100vh;margin:0;background:#f5f5f5;}}
.box{{background:white;padding:40px;border-radius:12px;box-shadow:0 4px 20px rgba(0,0,0,0.1);text-align:center;max-width:400px;}}
h2{{color:#28a745;margin-bottom:10px;}}p{{color:#666;}}
.spinner{{width:40px;height:40px;border:4px solid #f3f3f3;border-top:4px solid #667eea;border-radius:50%;animation:spin 1s linear infinite;margin:20px auto;}}
@keyframes spin{{to{{transform:rotate(360deg)}}}}
</style></head>
<body><div class="box"><div class="spinner"></div><h2>✅ 登录成功</h2><p>正在跳转到主控制台...</p></div>
<script>setTimeout(function(){{window.location.href='/';}}, 800);</script>
</body></html>"#
            )
        }
        _ => {
            error!("auth_callback: 缺少 code 或 state 参数");
            html_page("参数错误", "⚠️ 参数错误", "回调中缺少必要的 code 或 state 参数", "返回重试", "/sisu-login", "#f8961e")
        }
    }
}
