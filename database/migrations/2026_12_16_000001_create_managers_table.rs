use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("managers", |table| {
            table.id();
            table.string("name");
            table.string("email");
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.string("status").default("active").index();
            table.text("two_factor_secret").nullable();
            table.text("two_factor_recovery_codes").nullable();
            table.timestamp("two_factor_confirmed_at").nullable();
            table.timestamp("email_otp_enabled_at").nullable();
            table.remember_token();
            table.timestamp("last_login_at").nullable().index();
            table.timestamps();
            table.soft_deletes().index();
        })
        .await?;

    tx.query("CREATE UNIQUE INDEX managers_email_unique ON managers (email) WHERE deleted_at IS NULL")
        .statement()
        .await?;

    tx.schema()
        .create("manager_password_reset_tokens", |table| {
            table.string("email").primary();
            table.string("token");
            table.timestamp("created_at").nullable();
        })
        .await
}