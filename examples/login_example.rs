//! 登录示例 - 自动登录并爬取首页
//! 
//! 目标: http://localhost:8081/login
//! 用户名: admin
//! 密码: 123456
//! 
//! 【运行命令】:
//! cargo run --example login_example --features "spider/sync spider/chrome spider/chrome_intercept"

extern crate spider;

use std::time::Duration;
use spider::configuration::{ChromeEventTracker, WaitForIdleNetwork, WebAutomation};
use spider::features::chrome_common::RequestInterceptConfiguration;
use spider::hashbrown::HashMap;
use spider::tokio;
use spider::website::Website;

#[tokio::main]
async fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    
    println!("🚀 启动登录爬虫...");
    println!("🎯 目标: http://localhost:8081/login");
    println!("👤 用户名: admin");

    let mut automation_scripts = HashMap::new();
    let login_path = "/login".to_string();

    let login_script = r#"
        (function() {
            console.log('[Login] 开始自动登录...');
            
            const userInput = document.querySelector('input[name="userName"]') || document.querySelector('#username');
            const passInput = document.querySelector('input[name="pwd"]') || document.querySelector('#password');
            const submitBtn = document.querySelector('#submitbut2') || document.querySelector('input[type="submit"]');
            
            if (!userInput) {
                console.error('[Login] 未找到用户名输入框');
                return;
            }
            if (!passInput) {
                console.error('[Login] 未找到密码输入框');
                return;
            }
            
            userInput.value = 'admin';
            userInput.dispatchEvent(new Event('input', { bubbles: true }));
            userInput.dispatchEvent(new Event('change', { bubbles: true }));
            console.log('[Login] 用户名已填入: admin');
            
            passInput.value = '123456';
            passInput.dispatchEvent(new Event('input', { bubbles: true }));
            passInput.dispatchEvent(new Event('change', { bubbles: true }));
            console.log('[Login] 密码已填入: ******');
            
            if (submitBtn) {
                console.log('[Login] 点击登录按钮...');
                submitBtn.click();
            } else {
                console.warn('[Login] 未找到登录按钮，尝试表单提交');
                const form = userInput.closest('form');
                if (form) form.submit();
            }
        })();
    "#;

    automation_scripts.insert(
        login_path,
        Vec::from([
            WebAutomation::Evaluate(login_script.into()),
            WebAutomation::Wait(3000),
        ]),
    );

    let mut tracker = ChromeEventTracker::new(true, true);
    tracker.automation = true;

    let login_url = "http://localhost:8081/login";
    println!("✅ 开始页面: {}", login_url);

    let mut website: Website = Website::new(login_url)
        .with_chrome_intercept(RequestInterceptConfiguration::new(true))
        .with_wait_for_idle_network(Some(WaitForIdleNetwork::new(Some(Duration::from_secs(10)))))
        .with_limit(5)
        .with_event_tracker(Some(tracker))
        .with_automation_scripts(Some(automation_scripts))
        .build()
        .expect("构建 Website 失败");

    let mut rx = website.subscribe(16).unwrap();

    let handle = tokio::spawn(async move {
        let mut count = 0;
        while let Ok(page) = rx.recv().await {
            count += 1;
            let url = page.get_url();
            let html = page.get_html();

            println!("\n📄 [Page {}] {}", count, url);
            println!("   大小: {} bytes", html.len());

            if html.contains("admin") 
                || html.contains("欢迎") 
                || html.contains("dashboard") 
                || html.contains("Dashboard")
                || html.contains("logout")
                || html.contains("退出") {
                println!("   ✅ 检测到登录成功状态!");
            }

            if let Some(title) = extract_title(&html) {
                println!("   标题: {}", title);
            }
        }
        count
    });

    println!("⏳ 开始爬取...");
    let start = tokio::time::Instant::now();
    website.crawl().await;
    website.unsubscribe();
    
    let count = handle.await.unwrap_or(0);
    let links = website.get_all_links_visited().await;

    println!("\n=== 爬取完成 ===");
    println!("页面数: {}", count);
    println!("链接数: {}", links.len());
    println!("耗时: {:?}", start.elapsed());

    println!("\n访问的链接:");
    for link in links.iter().take(10) {
        println!("  - {}", link);
    }
}

fn extract_title(html: &str) -> Option<String> {
    let s = html.find("<title>")? + 7;
    let e = html[s..].find("</title>")?;
    Some(html[s..s+e].trim().to_string())
}
