use laravel::testing::prelude::*;

#[laravel::test]
async fn the_dashboard_page_renders(app: Application) {
    app.get("/dashboard").await.assert_ok();
}

#[laravel::test]
async fn the_root_redirects_to_dashboard(app: Application) {
    app.get("/").await.assert_redirect_to("/dashboard");
}

#[laravel::test]
async fn unknown_pages_return_not_found(app: Application) {
    app.get("/unknown").await.assert_not_found();
}
