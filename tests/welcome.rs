use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn security_headers_are_sent(app: Application) {
    let response = app.get("/").await;
    response
        .assert_ok()
        .assert_header("referrer-policy", "strict-origin-when-cross-origin");
    assert!(
        response
            .header("content-security-policy")
            .is_some_and(|value| value.contains("default-src 'self'"))
    );
}
