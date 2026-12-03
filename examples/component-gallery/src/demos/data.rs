//! Demos for data components: data grid, data table, table.

use penoos_ui_components::{
    DataColumn, DataGridProps, DataTableProps, TableProps, data_grid, data_table, table,
};
use penoos_ui_view::{Renderer, Shared};

use super::{group, variant};

/// A row for the data demos.
struct Person {
    name: &'static str,
    role: &'static str,
    teams: u32,
}

fn people() -> Vec<Person> {
    vec![
        Person {
            name: "Ada Lovelace",
            role: "Analyst",
            teams: 2,
        },
        Person {
            name: "Alan Turing",
            role: "Engineer",
            teams: 1,
        },
        Person {
            name: "Grace Hopper",
            role: "Engineer",
            teams: 3,
        },
        Person {
            name: "Margaret Hamilton",
            role: "Lead",
            teams: 2,
        },
    ]
}

fn columns() -> Vec<DataColumn<Person>> {
    vec![
        DataColumn::new("Name", |p: &Person| p.name.to_string())
            .sortable(|a, b| a.name.cmp(b.name)),
        DataColumn::new("Role", |p: &Person| p.role.to_string()),
        DataColumn::new("Teams", |p: &Person| p.teams.to_string())
            .sortable(|a, b| a.teams.cmp(&b.teams)),
    ]
}

pub(super) fn render<R: Renderer>(id: &str, r: &Shared<R>) -> Option<R::Node> {
    let node = match id {
        "data-grid" => group(
            r,
            vec![variant(
                r,
                "Sortable, paged",
                data_grid(
                    r,
                    DataGridProps::new(columns(), people())
                        .caption("Team members")
                        .page_size(2),
                ),
            )],
        ),
        "data-table" => group(
            r,
            vec![variant(
                r,
                "Sortable headers",
                data_table(
                    r,
                    DataTableProps::new(columns(), people())
                        .caption("Team members")
                        .empty_message("No people yet"),
                ),
            )],
        ),
        "table" => group(
            r,
            vec![variant(
                r,
                "Caption and row headers",
                table(
                    r,
                    TableProps::new(
                        vec!["Name", "Role"],
                        vec![
                            vec!["Ada Lovelace", "Analyst"],
                            vec!["Alan Turing", "Engineer"],
                        ],
                    )
                    .caption("Team")
                    .row_headers(true),
                ),
            )],
        ),
        _ => return None,
    };
    Some(node)
}
