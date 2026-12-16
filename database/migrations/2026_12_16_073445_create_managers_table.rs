use laravel::db::Transaction;
// $table->string('name');
// $table->string('email');
// $table->timestamp('email_verified_at')->nullable();
// $table->string('password');
// $table->string('status')->default(UserStatus::Active->value)->index();
// // Fortify TOTP + recovery codes; the email OTP flag is the app's own second factor.
// $table->text('two_factor_secret')->nullable();
// $table->text('two_factor_recovery_codes')->nullable();
// $table->timestamp('two_factor_confirmed_at')->nullable();
// $table->timestamp('email_otp_enabled_at')->nullable();
// $table->rememberToken();
// $table->timestamp('last_login_at')->nullable()->index();
// $table->timestamps();
// $table->softDeletes()->index();
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("managers", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.string('status).default("active")
            table.timestamps();
        })
        .await
}
