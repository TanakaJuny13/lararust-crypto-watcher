use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_see_the_login_page(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login")
        .equals("auth.user", json!(null));
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "on"),
        ])
        .await
        .assert_redirect_to("/watchlist")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn repeated_failed_logins_are_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let wrong = [("email", user.email.as_str()), ("password", "wrong-password")];

    for _ in 0..5 {
        app.post("/login").form(wrong).await.assert_invalid(&["email"]);
    }

    app.post("/login").form(wrong).await.assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_log_out(app: Application) {
    app.post("/logout").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn pages_share_only_the_users_public_details(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/watchlist").acting_as(&user).await.assert_inertia().equals(
        "auth.user",
        json!({ "id": user.id, "name": user.name, "email": user.email }),
    );

    Ok(())
}
