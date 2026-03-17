//! Chrome Web Automation - Final Fixed Version
//! 
//! 修复点:
//! 1. with_chrome_connection 参数改为 Some(...)
//! 2. 正确处理 get_all_links_visited 的返回类型 (HashSet -> 迭代打印)
//!
//! ⚠️ 前置条件 (必须先执行):
//! 在另一个终端窗口运行:
//! chrome.exe --remote-debugging-port=9222 --user-data-dir="C:\temp\chrome-debug" http://localhost:8081/zh/login
//!
//! 运行命令:
//! cargo run --example chrome_web_automation --features "spider/chrome spider/chrome_intercept"

extern crate spider;

use spider::configuration::{ChromeEventTracker, WebAutomation};
use spider::features::chrome_common::RequestInterceptConfiguration;
use spider::hashbrown::HashMap;
use spider::tokio;
use spider::website::Website;
use std::time::Duration;

#[tokio::main]
async fn main() {
    println!("🚀 启动最终修正版爬虫...");
    println!("⚠️  请确保已手动启动 Chrome (端口 9222)!");

    // 1. 准备自动化脚本
    let mut automation_scripts = HashMap::new();
    let login_path = "/zh/login".to_string();

    let js_code = r#"
        (function() {
            console.log('[Spider-Auto] 脚本执行开始...');
            const user = document.querySelector('input[name="username"]');
            const pass = document.querySelector('input[name="password"]');
            const btn = document.querySelector('#submitbut2');

            if (!user || !pass) { 
                console.error('[Spider-Auto] 未找到输入框! URL:', window.location.href);
                return; 
            }
            
            user.value = 'admin';
            user.dispatchEvent(new Event('input', { bubbles: true }));
            console.log('[Spider-Auto] 用户名已填');

            pass.value = '123456';
            pass.dispatchEvent(new Event('input', { bubbles: true }));
            console.log('[Spider-Auto] 密码已填');

            if (btn) {
                console.log('[Spider-Auto] 点击登录...');
                btn.click();
            } else {
                console.error('[Spider-Auto] 未找到按钮');
            }
        })();
    "#;

    automation_scripts.insert(
        login_path,
        Vec::from([
            WebAutomation::Evaluate(js_code.into()),
            WebAutomation::Wait(8000), 
        ]),
    );

    // 2. 配置追踪器
    let mut tracker = ChromeEventTracker::new(true, true);
    tracker.automation = true;

    let start_url = "http://localhost:8081/";
    let chrome_addr = "http://127.0.0.1:9222";

    println!("🔗 正在连接 Chrome: {}", chrome_addr);

    // 3. 构建 Website
    let mut website: Website = Website::new(start_url)
        .with_chrome_intercept(RequestInterceptConfiguration::new(true))
        .with_limit(50)
        .with_event_tracker(Some(tracker))
        .with_automation_scripts(Some(automation_scripts))
        .with_delay(200)
        // ✅ 修复 1: 使用 Some() 包裹
        .with_chrome_connection(Some(chrome_addr.to_string())) 
        .build()
        .expect("构建 Website 失败");

    println!("✅ 网站构建完成，准备爬取...");

    // 4. 订阅结果
    let mut rx = website.subscribe(32).unwrap();

    let receiver_task = tokio::spawn(async move {
        let mut count = 0;
        let global_timeout = Duration::from_secs(60); 
        let mut interval = tokio::time::interval(Duration::from_secs(5));
        
        println!("⏳ [Receiver] 监听数据中...");

        loop {
            tokio::select! {
                res = rx.recv() => {
                    match res {
                        Ok(page) => {
                            count += 1;
                            let url = page.get_url();
                            let html = page.get_html();
                            
                            println!("\n🕸️ [Page {}] {}", count, url);
                            
                            if html.contains("欢迎") || html.contains("Dashboard") || html.contains("logout") {
                                println!("   🎉 成功：检测到登录状态！");
                            } else {
                                println!("   ℹ️ 大小: {} bytes", html.len());
                            }
                        },
                        Err(e) => {
                            eprintln!("ℹ️ [Receiver] 通道关闭: {:?}", e);
                            break;
                        }
                    }
                },
                _ = interval.tick() => {
                    println!("⏰ [Heartbeat] 等待浏览器操作... (已收 {} 页)", count);
                },
                _ = tokio::time::sleep(global_timeout) => {
                    println!("⏰ [Receiver] 超时退出。");
                    break;
                }
            }
        }
        count
    });

    // 5. 执行爬取
    println!("⏳ [Main] 开始 crawl()...");
    let start = tokio::time::Instant::now();
    
    website.crawl().await;
    
    println!("✅ [Main] crawl() 完成 (耗时: {:?})", start.elapsed());
    
    let received_count = match receiver_task.await {
        Ok(c) => c,
        Err(_) => 0
    };
    
    // ✅ 修复 2: 正确获取并打印链接集合
    let links = website.get_all_links_visited().await;
    
    println!("\n=== 最终统计 ===");
    println!("接收到的页面数: {}", received_count);
    println!("访问链接总数: {}", links.len());
    
    // 遍历 HashSet 打印前 10 个
    let mut printed = 0;
    for link in links.iter() {
        if printed >= 10 {
            println!("  ... 还有 {} 条", links.len() - 10);
            break;
        }
        println!("  - {}", link);
        printed += 1;
    }
    
    if links.is_empty() {
        println!("\n⚠️ 无结果。请检查:");
        println!("   1. Chrome 是否真的在运行且地址栏是 localhost:8081/zh/login ?");
        println!("   2. F12 Console 是否有 '[Spider-Auto]' 日志？");
        println!("   3. Rust 程序有没有报 'connection refused' 错误？");
    } else {
        println!("\n✅ 爬虫成功结束！");
    }
}