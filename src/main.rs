use clap::{Command, arg};
use std::process::Command as BashCmd;
fn cli() -> Command {
    Command::new("blep")
        .about("Helper for SeaOX")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .allow_external_subcommands(true)
        .subcommand(
            Command::new("new")
                .about("Create new project")
                .arg(arg!(<NAME> "Name of new project"))
                .arg_required_else_help(true),
        )
        .subcommand(
            Command::new("make")
                .about("make something")
                .subcommand_required(true)
                .subcommand(Command::new("migration").arg(arg!(<NAME>"Name of migration")))
                .subcommand(Command::new("seeder").arg(arg!(<NAME>"Name of seeder"))),
        )
        .subcommand(Command::new("fmt").about("format project"))
        .subcommand(
            Command::new("db")
                .about("database commands")
                .subcommand_required(true)
                .subcommand(
                    Command::new("fresh")
                        .about("Drop all tables from the database, then reapply all migrations"),
                )
                .subcommand(
                    Command::new("refresh")
                        .about("Rollback all applied migrations, then reapply all migrations"),
                )
                .subcommand(Command::new("reset").about("Rollback all applied migrations"))
                .subcommand(Command::new("status").about("Check the status of all migrations"))
                .subcommand(Command::new("up").about("Apply pending migrations"))
                .subcommand(Command::new("down").about("Rollback applied migrations")),
        )
        .subcommand(Command::new("dep").about("Check dependencies"))
}

fn main() {
    let matches = cli().get_matches();

    match matches.subcommand() {
        Some(("new", sub_matches)) => {
            let name = sub_matches.get_one::<String>("NAME").expect("required");
            BashCmd::new("bash")
                .arg("-c")
                .arg("git clone https://github.com/toastxc/SeaOx.git")
                .status()
                .expect("failed to execute process");

            BashCmd::new("bash")
                .arg("-c")
                .arg(format!("mv SeaOx {name}"))
                .status()
                .expect("failed to execute process");
        }
        Some(("make", sub_matches)) => {
            let Some(subcommand) = sub_matches.subcommand() else {
                return println!("no");
            };
            match subcommand.0 {
                "migration" | "seeder" => {
                    let name = subcommand.1.get_one::<String>("NAME").expect("required");
                    BashCmd::new("bash")
                        .arg("-c")
                        .arg(format!(
                            "sea-orm-cli migrate generate {name} -d database/src/{}/",
                            subcommand.0
                        ))
                        .status()
                        .unwrap();
                }
                _ => {}
            }
        }
        Some(("fmt", _)) => {
            BashCmd::new("bash")
                .arg("-c")
                .arg("cargo fmt && dx fmt")
                .status()
                .unwrap();
        }

        Some(("db", a)) => {
            BashCmd::new("bash")
                .arg("-c")
                .arg("cargo r -p database")
                .status()
                .unwrap();
        }

        Some(("dep", _)) => {
            let deps = ["dx", "cargo", "sea-orm-cli", "git"];
            for dep in deps.iter() {
                BashCmd::new("bash")
                    .arg("-c")
                    .arg(format!("hash {dep}"))
                    .status()
                    .unwrap();
            }
        }
        _ => unreachable!(), // If all subcommands are defined above, anything else is unreachable!()
    }

    // Continued program logic goes here...
}
