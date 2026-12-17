use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("mfa_challenges", |table| {
            table.id();
            table.morphs("authenticatable");
            table.string("token_hash").length(64).unique();
            table.text("passkey_options").nullable();
            table.small_integer("attempts").default(0);
            table.timestamp("expires_at").index();
            table.timestamp("consumed_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("email_otps", |table| {
            table.id();
            table.morphs("authenticatable");
            table
                .foreign_id("mfa_challenge_id")
                .references("mfa_challenges")
                .cascade_on_delete();
            table.string("code_hash").length(64);
            table.timestamp("expires_at").index();
            table.timestamp("used_at").nullable();
            table.timestamps();

            table.index(["mfa_challenge_id", "expires_at"]);
        })
        .await?;

    tx.schema()
        .create("trusted_devices", |table| {
            table.id();
            table.morphs("authenticatable");
            table.string("token_hash").length(64).unique();
            table.string("name");
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.timestamp("last_used_at").nullable();
            table.timestamp("expires_at").index();
            table.timestamps();

            table.index(["authenticatable_type", "authenticatable_id", "expires_at"]);
        })
        .await
}
