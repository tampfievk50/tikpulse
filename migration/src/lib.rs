pub use sea_orm_migration::prelude::*;

mod m20261223_000001_create_workspaces_table;
mod m20261223_000002_create_shops_and_products_tables;
mod m20261223_000003_create_product_snapshots_table;
mod m20261223_000004_create_product_scores_table;
mod m20261223_000005_create_connector_jobs_table;
mod m20261223_000006_create_alert_rules_table;
mod m20261223_000007_create_content_scripts_table;
mod m20261223_000008_create_kanban_items_table;
mod m20261223_000009_add_acceleration_to_product_scores;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261223_000001_create_workspaces_table::Migration),
            Box::new(m20261223_000002_create_shops_and_products_tables::Migration),
            Box::new(m20261223_000003_create_product_snapshots_table::Migration),
            Box::new(m20261223_000004_create_product_scores_table::Migration),
            Box::new(m20261223_000005_create_connector_jobs_table::Migration),
            Box::new(m20261223_000006_create_alert_rules_table::Migration),
            Box::new(m20261223_000007_create_content_scripts_table::Migration),
            Box::new(m20261223_000008_create_kanban_items_table::Migration),
            Box::new(m20261223_000009_add_acceleration_to_product_scores::Migration),
        ]
    }
}
