//! Schema object transfer: tables, views, routines, triggers.

use crate::config::TransferConfig;
use crate::error::Result;
use crate::event::{EventSink, Level};
use crate::schema::{
    get_create_routine, get_create_table, get_create_trigger, get_create_view, get_routines,
    get_triggers, get_views, TableInfo,
};
use mysql_async::prelude::Queryable;
use mysql_async::Conn;

fn is_already_exists(e: &mysql_async::Error) -> bool {
    e.to_string().to_lowercase().contains("already exists")
}

pub async fn transfer_schema(
    source: &mut Conn,
    dest: &mut Conn,
    cfg: &TransferConfig,
    tables: &[TableInfo],
    sink: &EventSink,
) -> Result<()> {
    sink.log(Level::Info, format!("Transferring schema for {} table(s)...", tables.len()));

    dest.query_drop("SET FOREIGN_KEY_CHECKS = 0").await?;
    for t in tables {
        let ddl = get_create_table(source, &t.name).await?;
        if cfg.dry_run {
            sink.log(Level::DryRun, format!("Would create table `{}`", t.name));
            continue;
        }
        if cfg.drop_existing {
            dest.query_drop(format!("DROP TABLE IF EXISTS `{}`", t.name)).await?;
        }
        match dest.query_drop(&ddl).await {
            Ok(()) => sink.log(Level::Info, format!("Created table `{}`", t.name)),
            Err(e) if is_already_exists(&e) => {
                sink.log(Level::Info, format!("Table `{}` already exists, skipping", t.name));
            }
            Err(e) => sink.log(Level::Warn, format!("Failed to create table `{}`: {e}", t.name)),
        }
    }
    dest.query_drop("SET FOREIGN_KEY_CHECKS = 1").await?;

    if cfg.include_views {
        for view in get_views(source).await? {
            let ddl = get_create_view(source, &view).await?;
            if cfg.dry_run {
                sink.log(Level::DryRun, format!("Would create view `{view}`"));
                continue;
            }
            if cfg.drop_existing {
                dest.query_drop(format!("DROP VIEW IF EXISTS `{view}`")).await?;
            }
            match dest.query_drop(&ddl).await {
                Ok(()) => sink.log(Level::Info, format!("Created view `{view}`")),
                Err(e) => sink.log(Level::Warn, format!("Failed to create view `{view}`: {e}")),
            }
        }
    }

    if cfg.include_routines {
        for r in get_routines(source).await? {
            let ddl = get_create_routine(source, &r.name, &r.kind).await?;
            if cfg.dry_run {
                sink.log(Level::DryRun, format!("Would create {} `{}`", r.kind, r.name));
                continue;
            }
            let keyword = if r.kind.eq_ignore_ascii_case("PROCEDURE") { "PROCEDURE" } else { "FUNCTION" };
            if cfg.drop_existing {
                dest.query_drop(format!("DROP {keyword} IF EXISTS `{}`", r.name)).await?;
            }
            match dest.query_drop(&ddl).await {
                Ok(()) => sink.log(Level::Info, format!("Created {} `{}`", r.kind.to_lowercase(), r.name)),
                Err(e) => sink.log(Level::Warn, format!("Failed to create {} `{}`: {e}", r.kind.to_lowercase(), r.name)),
            }
        }
    }

    if cfg.include_triggers {
        for trigger in get_triggers(source).await? {
            let ddl = get_create_trigger(source, &trigger).await?;
            if cfg.dry_run {
                sink.log(Level::DryRun, format!("Would create trigger `{trigger}`"));
                continue;
            }
            if cfg.drop_existing {
                dest.query_drop(format!("DROP TRIGGER IF EXISTS `{trigger}`")).await?;
            }
            match dest.query_drop(&ddl).await {
                Ok(()) => sink.log(Level::Info, format!("Created trigger `{trigger}`")),
                Err(e) => sink.log(Level::Warn, format!("Failed to create trigger `{trigger}`: {e}")),
            }
        }
    }

    Ok(())
}
