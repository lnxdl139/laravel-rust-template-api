use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("permissions", |table| {
            table.id();
            table.string("name");
            table.string("guard_name");
            table.timestamps();

            table.unique(["name", "guard_name"]);
        })
        .await?;

    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name");
            table.string("guard_name");
            table.timestamps();

            table.unique(["name", "guard_name"]);
        })
        .await?;

    tx.schema()
        .create("model_has_permissions", |table| {
            table
                .foreign_id("permission_id")
                .references("permissions")
                .cascade_on_delete();
            table.string("model_type");
            table.big_integer("model_id");

            table.index(["model_id", "model_type"]);
            table.primary(["permission_id", "model_id", "model_type"]);
        })
        .await?;

    tx.schema()
        .create("model_has_roles", |table| {
            table
                .foreign_id("role_id")
                .references("roles")
                .cascade_on_delete();
            table.string("model_type");
            table.big_integer("model_id");

            table.index(["model_id", "model_type"]);
            table.primary(["role_id", "model_id", "model_type"]);
        })
        .await?;

    tx.schema()
        .create("role_has_permissions", |table| {
            table
                .foreign_id("permission_id")
                .references("permissions")
                .cascade_on_delete();
            table
                .foreign_id("role_id")
                .references("roles")
                .cascade_on_delete();

            table.primary(["permission_id", "role_id"]);
        })
        .await
}
