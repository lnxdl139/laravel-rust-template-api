use laravel::testing::prelude::*;
use laravel::mail::Mailable;
use app::mail::VerifyEmailMail;
use app::lang::Locale;

#[laravel::test]
async fn mail_building_works(_app: Application) {
    let mail = VerifyEmailMail {
        locale: Locale::En,
        verification_url: "https://example.com/verify".to_string(),
        expire_minutes: 60,
    };
    let _message = mail.build().expect("build mail");
}
