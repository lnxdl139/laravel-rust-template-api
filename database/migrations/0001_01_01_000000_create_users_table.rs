use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email");
            table.timestamp("email_verified_at").nullable();
            // Pending email change waits here until confirmed via signed link...
            table.string("pending_email").nullable();
            table.timestamp("pending_email_requested_at").nullable();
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

    // Soft-deleted accounts must not block new registrations with the same email...
    if matches!(tx.driver(), Driver::Postgres | Driver::Sqlite) {
        tx.query("CREATE UNIQUE INDEX users_email_unique ON users (email) WHERE deleted_at IS NULL")
            .statement()
            .await?;
    } else {
        tx.schema()
            .alter("users", |table| {
                table.unique(["email"]);
            })
            .await?;
    }

    tx.schema()
        .create("password_reset_tokens", |table| {
            table.string("email").primary();
            table.string("token");
            table.timestamp("created_at").nullable();
        })
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
