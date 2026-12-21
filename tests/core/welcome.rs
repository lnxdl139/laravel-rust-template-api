use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    let _res = app.get("/").await.assert_ok();
}
