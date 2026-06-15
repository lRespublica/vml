use std::io;
use std::path::PathBuf;

use anyhow::{bail, Result};
use byte_unit::Byte;
use clap::{crate_version, value_parser, Arg, ArgAction, ArgGroup, Command, ValueHint};
use clap_complete::{generate, Generator, Shell};

fn print_completions<G: Generator>(gen: G, app: &mut Command) {
    generate(gen, app, app.get_name().to_string(), &mut io::stdout());
}

pub fn completion(shell: &str) -> Result<()> {
    let mut app = build_cli();
    if let Ok(gen) = shell.parse::<Shell>() {
        print_completions(gen, &mut app)
    } else {
        bail!("Unknown shell `{}` for completion", shell)
    }

    Ok(())
}

pub fn build_cli() -> clap::Command {
    Command::new("vml")
        .about("virtual machines manage utility")
        .version(crate_version!())
        .arg_required_else_help(true)
        .allow_external_subcommands(true)
        .infer_subcommands(true)
        .infer_long_args(true)
        .arg(
            Arg::new("log-level")
                .long("log-level")
                .value_parser(["off", "error", "warn", "info", "debug", "trace"])

                .help("Set log level"),
        )
        .arg(Arg::new("all-vms").long("all-vms").help("Specify all vms").action(ArgAction::SetTrue))
        .arg(
            Arg::new("host")
                .long("host")
                .short('H')

                .help("Run vml command on host"),
        )
        .arg(
            Arg::new("vm-config")
                .long("vm-config")
                .help("Path to vm config replacement (use tera templates)")
                .value_hint(ValueHint::FilePath)

        )
        .arg(
            Arg::new("minimal-vm-config")
                .long("minimal-vm-config")
                .help("Replace vm config with minimal one").action(ArgAction::SetTrue),
        )
        .group(ArgGroup::new("vm-config-group").args(&["vm-config", "minimal-vm-config"]))
        .subcommand(
            Command::new("image")
                .about("command to work with vm images")
                .subcommand_required(true)
                .arg_required_else_help(true)
                .subcommand(Command::new("available").about("list available to pull vm images"))
                .subcommand(
                    Command::new("add")
                        .about("add image")
                        .arg(
                            Arg::new("name")
                                .long("name")
                                .short('n')
                                .required(true)

                        )
                        .arg(
                            Arg::new("url")
                                .long("url")
                                .short('u')
                                .required(true)

                        )
                        .arg(
                            Arg::new("change")
                                .long("change")

                                .default_values(["update-all"])
                                .num_args(0..),
                        )
                        .arg(
                            Arg::new("properties")
                                .long("properties")

                                .num_args(1..),
                        )
                        .arg(
                            Arg::new("description")
                                .long("description")
                                .short('d')

                        )
                        .arg(
                            Arg::new("update-after-days")
                                .long("update-after-days")

                                .value_parser(value_parser!(u64)),
                        )
                        .arg(Arg::new("pull").long("pull").action(ArgAction::SetTrue))
                        .arg(Arg::new("no-pull").long("no-pull").action(ArgAction::SetTrue))
                        .arg(
                            Arg::new("no-progress-bar")
                                .long("no-progress-bar")
                                .help("do not show progress bar").action(ArgAction::SetTrue),
                        )
                        .group(ArgGroup::new("pull-group").args(&["pull", "no-pull"])),
                )
                .subcommand(
                    Command::new("remove")
                        .about("remove images")
                        .visible_alias("rm")
                        .arg(Arg::new("all").long("all").short('a').action(ArgAction::SetTrue))
                        .arg(
                            Arg::new("images")
                                .long("images")
                                .short('i')

                                .num_args(1..),
                        )
                        .arg(Arg::new("IMAGE")),
                )
                .subcommand(Command::new("list").about("list vm images").visible_alias("ls"))
                .subcommand(
                    Command::new("pull")
                        .about("pull vm images")
                        .arg(
                            Arg::new("available")
                                .long("available")
                                .short('a')
                                .help("pull all available images").action(ArgAction::SetTrue),
                        )
                        .arg(Arg::new("IMAGES").num_args(1..))
                        .arg(
                            Arg::new("exists")
                                .long("exists")
                                .short('e')
                                .help("pull all existing in images directory images").action(ArgAction::SetTrue),
                        )
                        .arg(
                            Arg::new("outdate")
                                .long("outdate")
                                .short('o')
                                .help("pull all outdate images").action(ArgAction::SetTrue),
                        )
                        .arg(
                            Arg::new("no-progress-bar")
                                .long("no-progress-bar")
                                .help("do not show progress bar").action(ArgAction::SetTrue),
                        )
                        .group(
                            ArgGroup::new("specified_by")
                                .args(&["IMAGES", "available", "exists", "outdate"])
                                .required(true),
                        ),
                )
                .subcommand(
                    Command::new("store")
                        .about("store vm disk as image")
                        .arg(
                            Arg::new("image")
                                .help("stored image name (allow templates) [hyphenized vm name]")
                                .long("image")
                                .short('i')

                        )
                        .arg(
                            Arg::new("force")
                                .help("rewrite existing image")
                                .long("force")
                                .short('f').action(ArgAction::SetTrue),
                        )
                        .arg(Arg::new("NAME").required(true))
                        .arg(
                            Arg::new("names")
                                .long("names")
                                .short('n')

                                .num_args(1..),
                        )
                        .arg(
                            Arg::new("parents")
                                .long("parents")
                                .short('p')

                                .num_args(1..),
                        )
                        .arg(
                            Arg::new("tags")
                                .long("tags")
                                .short('t')

                                .num_args(1..),
                        ),
                ),
        )
        .subcommand(
            Command::new("create")
                .about("create virtual machine")
                .arg(Arg::new("NAME"))
                .arg(
                    Arg::new("names")
                        .long("names")
                        .short('n')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("name-same-image")
                        .help("use this value as image and as vm name")
                        .long("name-same-image")
                        .short('N')
                        .value_name("name")

                )
                .arg(Arg::new("image").long("image").short('i'))
                .arg(Arg::new("nproc").long("nproc"))
                .arg(Arg::new("memory").long("memory").short('m'))
                .arg(
                    Arg::new("minimum-disk-size")
                        .help("increase vm disk size to this value")
                        .long("minimum-disk-size")

                        .value_name("size")
                        .value_parser(|s: &str| -> Result<String, String> {
                            Byte::from_str(s).map(|b| b.to_string()).map_err(|e| e.to_string())
                        }),
                )
                .arg(Arg::new("ssh-user").long("ssh-user").value_name("user"))
                .arg(Arg::new("ssh-key").long("ssh-key").value_name("key"))
                .arg(
                    Arg::new("properties")
                        .help("set image specific properties such as gui")
                        .long("properties")

                        .num_args(1..),
                )
                .arg(
                    Arg::new("net-tap")
                        .help("use qemu tap network with specified tap")
                        .long("net-tap")
                        .value_name("tap")

                )
                .arg(
                    Arg::new("net-address")
                        .help("vm ip address, used for qemu tap network")
                        .long("net-address")

                        .value_name("address")
                        .requires("net-tap")
                        .conflicts_with_all(&["net-user", "net-none"]),
                )
                .arg(
                    Arg::new("net-gateway")
                        .help("vm gateway, used for qemu tap network")
                        .long("net-gateway")

                        .value_name("gateway")
                        .requires("net-tap")
                        .conflicts_with_all(&["net-user", "net-none"]),
                )
                .arg(
                    Arg::new("net-nameservers")
                        .help("vm nameservers, used for qemu tap network")
                        .long("net-nameservers")

                        .num_args(1..)
                        .value_name("nameservers")
                        .requires("net-tap")
                        .conflicts_with_all(&["net-user", "net-none"]),
                )
                .arg(Arg::new("net-none").help("do not use network").long("net-none").action(ArgAction::SetTrue))
                .arg(Arg::new("net-user").help("use qemu user network").long("net-user").action(ArgAction::SetTrue))
                .arg(Arg::new("nic-model").long("nic-model"))
                .arg(
                    Arg::new("cloud-init-image")
                        .long("cloud-init-image")

                        .value_parser(value_parser!(PathBuf)),
                )
                .arg(Arg::new("cloud-init").long("cloud-init").action(ArgAction::SetTrue))
                .arg(Arg::new("no-cloud-init").long("no-cloud-init").action(ArgAction::SetTrue))
                .arg(
                    Arg::new("display-console").long("display-console").help("use qemu nographic").action(ArgAction::SetTrue),
                )
                .arg(Arg::new("display-gtk").help("use qemu gtk display").long("display-gtk").action(ArgAction::SetTrue))
                .arg(Arg::new("display-none").help("does not use display").long("display-none").action(ArgAction::SetTrue))
                .arg(
                    Arg::new("exists-fail")
                        .help("return error on creation if vm already exists")
                        .long("exists-fail").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("exists-ignore")
                        .help("skip creation if vm already exists")
                        .long("exists-ignore").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("exists-replace")
                        .help("replace disk if vm already exists")
                        .long("exists-replace").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("no-progress-bar")
                        .long("no-progress-bar")
                        .help("do not show progress bar").action(ArgAction::SetTrue),
                )
                .group(ArgGroup::new("net").args(&["net-tap", "net-none", "net-user"]))
                .group(ArgGroup::new("cloud-init-group").args(&["cloud-init", "no-cloud-init"]))
                .group(ArgGroup::new("display").args(&[
                    "display-gtk",
                    "display-none",
                    "display-console",
                ]))
                .group(ArgGroup::new("exists").args(&[
                    "exists-fail",
                    "exists-ignore",
                    "exists-replace",
                ]))
                .group(
                    ArgGroup::new("name_group")
                        .args(&["names", "name-same-image", "NAME"])
                        .required(true),
                ),
        )
        .subcommand(
            Command::new("start")
                .about("start virtual machines")
                .arg(Arg::new("NAME"))
                .arg(
                    Arg::new("names")
                        .long("names")
                        .short('n')

                        .num_args(1..),
                )
                .arg(Arg::new("ssh").help("ssh to vm after start").long("ssh").action(ArgAction::SetTrue))
                .arg(Arg::new("no-ssh").help("do not ssh to vm after start").long("no-ssh").action(ArgAction::SetTrue))
                .arg(Arg::new("wait-ssh").long("wait-ssh").action(ArgAction::SetTrue))
                .arg(Arg::new("no-wait-ssh").long("no-wait-ssh").action(ArgAction::SetTrue))
                .arg(Arg::new("cloud-init").long("cloud-init").short('c').action(ArgAction::SetTrue))
                .arg(Arg::new("no-cloud-init").long("no-cloud-init").action(ArgAction::SetTrue))
                .arg(
                    Arg::new("display-console").long("display-console").help("use qemu nographic").action(ArgAction::SetTrue),
                )
                .arg(Arg::new("display-gtk").help("use qemu gtk display").long("display-gtk").action(ArgAction::SetTrue))
                .arg(Arg::new("display-none").help("does not use display").long("display-none").action(ArgAction::SetTrue))
                .arg(
                    Arg::new("snapshot")
                        .long("snapshot")
                        .help("discard changes created during this start").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("running-fail")
                        .help("return error on starting if vm already running")
                        .long("running-fail").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("running-ignore")
                        .help("skip starting if vm already running")
                        .long("running-ignore").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("running-restart")
                        .help("restart vm if it is running already")
                        .long("running-restart")
                        .alias("running-stop").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("drives")
                        .long("drives")
                        .short('d')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("parents")
                        .long("parents")
                        .short('p')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("tags")
                        .long("tags")
                        .short('t')

                        .num_args(1..),
                )
                .group(ArgGroup::new("ssh-group").args(&["ssh", "no-ssh"]))
                .group(ArgGroup::new("wait-ssh-group").args(&["wait-ssh", "no-wait-ssh"]))
                .group(ArgGroup::new("display").args(&[
                    "display-gtk",
                    "display-none",
                    "display-console",
                ]))
                .group(ArgGroup::new("running-group").args(&[
                    "running-fail",
                    "running-ignore",
                    "running-restart",
                ]))
                .group(ArgGroup::new("cloud-init-group").args(&["cloud-init", "no-cloud-init"])),
        )
        .subcommand(
            Command::new("run")
                .about("shortcut to create and start")
                .arg(Arg::new("NAME"))
                .arg(
                    Arg::new("names")
                        .long("names")
                        .short('n')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("name-same-image")
                        .help("use this value as image and as vm name")
                        .long("name-same-image")
                        .short('N')
                        .value_name("name")

                )
                .arg(Arg::new("ssh").help("ssh to vm after start").long("ssh").action(ArgAction::SetTrue))
                .arg(Arg::new("no-ssh").help("do not ssh to vm after start").long("no-ssh").action(ArgAction::SetTrue))
                .arg(Arg::new("wait-ssh").long("wait-ssh").action(ArgAction::SetTrue))
                .arg(Arg::new("no-wait-ssh").long("no-wait-ssh").action(ArgAction::SetTrue))
                .arg(
                    Arg::new("cloud-init-image")
                        .long("cloud-init-image")

                        .value_parser(value_parser!(PathBuf)),
                )
                .arg(Arg::new("cloud-init").long("cloud-init").short('c').action(ArgAction::SetTrue))
                .arg(Arg::new("no-cloud-init").long("no-cloud-init").action(ArgAction::SetTrue))
                .arg(
                    Arg::new("snapshot")
                        .long("snapshot")
                        .help("discard changes created during this start").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("drives")
                        .long("drives")
                        .short('d')

                        .num_args(1..),
                )
                .arg(Arg::new("image").long("image").short('i'))
                .arg(Arg::new("nproc").long("nproc"))
                .arg(Arg::new("memory").long("memory").short('m'))
                .arg(
                    Arg::new("minimum-disk-size")
                        .help("increase vm disk size to this value")
                        .long("minimum-disk-size")

                        .value_name("size")
                        .value_parser(|s: &str| -> Result<String, String> {
                            Byte::from_str(s).map(|b| b.to_string()).map_err(|e| e.to_string())
                        }),
                )
                .arg(Arg::new("ssh-user").long("ssh-user").value_name("user"))
                .arg(Arg::new("ssh-key").long("ssh-key").value_name("key"))
                .arg(
                    Arg::new("properties")
                        .help("set image specific properties such as gui")
                        .long("properties")

                        .num_args(1..),
                )
                .arg(
                    Arg::new("net-tap")
                        .help("use qemu tap network with specified tap")
                        .long("net-tap")
                        .value_name("tap")

                )
                .arg(
                    Arg::new("net-address")
                        .help("vm ip address, used for qemu tap network")
                        .long("net-address")

                        .value_name("address")
                        .requires("net-tap")
                        .conflicts_with_all(&["net-user", "net-none"]),
                )
                .arg(
                    Arg::new("net-gateway")
                        .help("vm gateway, used for qemu tap network")
                        .long("net-gateway")

                        .value_name("gateway")
                        .requires("net-tap")
                        .conflicts_with_all(&["net-user", "net-none"]),
                )
                .arg(
                    Arg::new("net-nameservers")
                        .help("vm nameservers, used for qemu tap network")
                        .long("net-nameservers")

                        .num_args(1..)
                        .value_name("nameservers")
                        .requires("net-tap")
                        .conflicts_with_all(&["net-user", "net-none"]),
                )
                .arg(
                    Arg::new("running-fail")
                        .help("return error on starting if vm already running")
                        .long("running-fail").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("running-ignore")
                        .help("skip starting if vm already running")
                        .long("running-ignore").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("running-restart")
                        .help("restart vm if it is running already")
                        .long("running-restart")
                        .alias("running-stop").action(ArgAction::SetTrue),
                )
                .arg(Arg::new("net-none").help("do not use network").long("net-none").action(ArgAction::SetTrue))
                .arg(Arg::new("net-user").help("use qemu user network").long("net-user").action(ArgAction::SetTrue))
                .arg(Arg::new("nic-model").long("nic-model"))
                .arg(
                    Arg::new("display-console").long("display-console").help("use qemu nographic").action(ArgAction::SetTrue),
                )
                .arg(Arg::new("display-gtk").help("use qemu gtk display").long("display-gtk").action(ArgAction::SetTrue))
                .arg(Arg::new("display-none").help("does not use display").long("display-none").action(ArgAction::SetTrue))
                .arg(
                    Arg::new("exists-fail")
                        .help("return error on creation if vm already exists")
                        .long("exists-fail").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("exists-ignore")
                        .help("skip creation if vm already exists")
                        .long("exists-ignore").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("exists-replace")
                        .help("replace disk if vm already exists")
                        .long("exists-replace").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("no-progress-bar")
                        .long("no-progress-bar")
                        .help("do not show progress bar").action(ArgAction::SetTrue),
                )
                .group(ArgGroup::new("net").args(&["net-tap", "net-none", "net-user"]))
                .group(ArgGroup::new("display").args(&[
                    "display-gtk",
                    "display-none",
                    "display-console",
                ]))
                .group(ArgGroup::new("exists").args(&[
                    "exists-fail",
                    "exists-ignore",
                    "exists-replace",
                ]))
                .group(ArgGroup::new("running-group").args(&[
                    "running-fail",
                    "running-ignore",
                    "running-restart",
                ]))
                .group(ArgGroup::new("ssh-group").args(&["ssh", "no-ssh"]))
                .group(ArgGroup::new("wait-ssh-group").args(&["wait-ssh", "no-wait-ssh"]))
                .group(ArgGroup::new("cloud-init-group").args(&["cloud-init", "no-cloud-init"]))
                .group(
                    ArgGroup::new("name_group")
                        .args(&["names", "name-same-image", "NAME"])
                        .required(true),
                ),
        )
        .subcommand(
            Command::new("clean")
                .about("clean virtual machines")
                .arg(
                    Arg::new("program")
                        .long("program")
                        .value_parser(value_parser!(PathBuf))

                        .help("cleanup program"),
                )
                .arg(Arg::new("NAME"))
                .arg(
                    Arg::new("names")
                        .long("names")
                        .short('n')

                        .num_args(1..),
                )
                .arg(Arg::new("all").long("all").short('a').action(ArgAction::SetTrue))
                .arg(
                    Arg::new("parents")
                        .long("parents")
                        .short('p')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("tags")
                        .long("tags")
                        .short('t')

                        .num_args(1..),
                ),
        )
        .subcommand(
            Command::new("stop")
                .about("stop virtual machines")
                .arg(Arg::new("force").long("force").short('f').action(ArgAction::SetTrue))
                .arg(Arg::new("NAME"))
                .arg(
                    Arg::new("names")
                        .long("names")
                        .short('n')

                        .num_args(1..),
                )
                .arg(Arg::new("all").long("all").short('a').action(ArgAction::SetTrue))
                .arg(
                    Arg::new("parents")
                        .long("parents")
                        .short('p')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("tags")
                        .long("tags")
                        .short('t')

                        .num_args(1..),
                ),
        )
        .subcommand(
            Command::new("ssh")
                .about("ssh to a virtual machine")
                .arg(
                    Arg::new("ssh-options")
                        .long("ssh-options")
                        .num_args(1..),
                )
                .arg(Arg::new("NAME"))
                .arg(
                    Arg::new("names")
                        .long("names")
                        .short('n')

                        .num_args(1..),
                )
                .arg(Arg::new("rm").long("rm").help("remove vm after ssh").action(ArgAction::SetTrue))
                .arg(Arg::new("A").short('A').help("pass -A to ssh command").action(ArgAction::SetTrue))
                .arg(Arg::new("N").short('N').help("pass -N to ssh command").action(ArgAction::SetTrue))
                .arg(Arg::new("Y").short('Y').help("pass -Y to ssh command").action(ArgAction::SetTrue))
                .arg(Arg::new("f").short('f').help("pass -f to ssh command").action(ArgAction::SetTrue))
                .arg(
                    Arg::new("L")
                        .short('L')

                        .value_name("address")
                        .help("same as -L ssh option"),
                )
                .arg(
                    Arg::new("R")
                        .short('R')

                        .value_name("address")
                        .help("same as -R ssh option"),
                )
                .arg(
                    Arg::new("W")
                        .short('W')

                        .value_name("host_port")
                        .help("same as -W ssh option"),
                )
                .arg(
                    Arg::new("check")
                        .long("check")
                        .help("fail on first command with non zero return code").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("cmd")
                        .long("cmd")
                        .short('c')

                        .num_args(1..)
                        .value_hint(ValueHint::CommandString),
                )
                .arg(
                    Arg::new("parents")
                        .long("parents")
                        .short('p')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("user")
                        .long("user")
                        .short('u')

                        .value_hint(ValueHint::Username),
                )
                .arg(
                    Arg::new("tags")
                        .long("tags")
                        .short('t')

                        .num_args(1..),
                ),
        )
        .subcommand(
            Command::new("rsync-to")
                .about("rsync to a virtual machine, default destination is home")
                .arg(Arg::new("NAME"))
                .arg(
                    Arg::new("names")
                        .long("names")
                        .short('n')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("rsync-options")
                        .long("rsync-options")
                        .allow_hyphen_values(true)
                        .num_args(1..),
                )
                .arg(
                    Arg::new("archive")
                        .long("archive")
                        .short('a')
                        .help("pass --archive to rsync command").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("verbose")
                        .long("verbose")
                        .short('v')
                        .help("pass --verbose to rsync command").action(ArgAction::SetTrue),
                )
                .arg(Arg::new("check").long("check").help("fail on rsync error").action(ArgAction::SetTrue))
                .arg(Arg::new("no-check").long("no-check").help("do not fail on rsync error").action(ArgAction::SetTrue))
                .arg(Arg::new("P").short('P').help("pass -P to rsync command").action(ArgAction::SetTrue))
                .arg(
                    Arg::new("parents")
                        .long("parents")
                        .short('p')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("user")
                        .long("user")
                        .short('u')

                        .value_hint(ValueHint::Username),
                )
                .arg(
                    Arg::new("tags")
                        .long("tags")
                        .short('t')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("destination")
                        .long("destination")

                        .short('d')
                        .value_hint(ValueHint::AnyPath),
                )
                .arg(Arg::new("list").long("list").short('l').action(ArgAction::SetTrue))
                .arg(
                    Arg::new("sources")
                        .long("sources")
                        .short('s')
                        .value_hint(ValueHint::AnyPath)

                        .num_args(1..),
                )
                .arg(
                    Arg::new("template")
                        .long("template")
                        .value_hint(ValueHint::AnyPath)

                )
                .group(ArgGroup::new("check-group").args(&["check", "no-check"]))
                .group(ArgGroup::new("source").args(&["sources", "template"]).required(true))
                .group(ArgGroup::new("action").args(&["destination", "list"])),
        )
        .subcommand(
            Command::new("rsync-from")
                .about("rsync from a virtual machine, default destination is CWD")
                .arg(Arg::new("NAME"))
                .arg(
                    Arg::new("names")
                        .long("names")
                        .short('n')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("rsync-options")
                        .long("rsync-options")
                        .allow_hyphen_values(true)
                        .num_args(1..),
                )
                .arg(
                    Arg::new("archive")
                        .long("archive")
                        .short('a')
                        .help("pass --archive to rsync command").action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("verbose")
                        .long("verbose")
                        .short('v')
                        .help("pass --verbose to rsync command").action(ArgAction::SetTrue),
                )
                .arg(Arg::new("P").short('P').help("pass -P to rsync command").action(ArgAction::SetTrue))
                .arg(
                    Arg::new("parents")
                        .long("parents")
                        .short('p')

                        .num_args(1..),
                )
                .arg(Arg::new("check").long("check").help("fail on rsync error").action(ArgAction::SetTrue))
                .arg(Arg::new("no-check").long("no-check").help("do not fail on rsync error").action(ArgAction::SetTrue))
                .arg(
                    Arg::new("user")
                        .long("user")
                        .short('u')

                        .value_hint(ValueHint::Username),
                )
                .arg(
                    Arg::new("tags")
                        .long("tags")
                        .short('t')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("destination")
                        .long("destination")

                        .short('d')
                        .value_hint(ValueHint::AnyPath),
                )
                .arg(Arg::new("list").long("list").short('l').action(ArgAction::SetTrue))
                .arg(
                    Arg::new("sources")
                        .long("sources")
                        .short('s')
                        .value_hint(ValueHint::AnyPath)

                        .num_args(1..)
                        .required(true),
                )
                .group(ArgGroup::new("check-group").args(&["check", "no-check"]))
                .group(ArgGroup::new("action").args(&["destination", "list"])),
        )
        .subcommand(
            Command::new("show")
                .about("show virtual machines")
                .arg(Arg::new("NAME"))
                .arg(
                    Arg::new("names")
                        .long("names")
                        .short('n')

                        .num_args(1..),
                )
                .arg(Arg::new("all").long("all").short('a').action(ArgAction::SetTrue))
                .arg(Arg::new("format-debug").long("format-debug").short('d').action(ArgAction::SetTrue))
                .arg(Arg::new("format-json").long("format-json").short('j').action(ArgAction::SetTrue))
                .arg(Arg::new("format-table").long("format-table").action(ArgAction::SetTrue))
                .arg(
                    Arg::new("parents")
                        .long("parents")
                        .short('p')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("tags")
                        .long("tags")
                        .short('t')

                        .num_args(1..),
                )
                .arg(Arg::new("running").long("running").short('r').action(ArgAction::SetTrue))
                .group(ArgGroup::new("format").args(&["format-debug", "format-json"])),
        )
        .subcommand(Command::new("scp").about("show how to use scp with vml vms"))
        .subcommand(
            Command::new("list")
                .about("list virtual machines")
                .visible_alias("ls")
                .alias("l")
                .arg(Arg::new("NAME"))
                .arg(
                    Arg::new("names")
                        .long("names")
                        .short('n')

                        .num_args(1..),
                )
                .arg(Arg::new("fold").long("fold").short('f').action(ArgAction::SetTrue))
                .arg(Arg::new("unfold").long("unfold").short('u').action(ArgAction::SetTrue))
                .arg(Arg::new("all").long("all").short('a').action(ArgAction::SetTrue))
                .arg(Arg::new("running").long("running").short('r').action(ArgAction::SetTrue))
                .arg(
                    Arg::new("parents")
                        .long("parents")
                        .short('p')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("tags")
                        .long("tags")
                        .short('t')

                        .num_args(1..),
                )
                .group(ArgGroup::new("all_running").args(&["all", "running"]))
                .group(ArgGroup::new("fold_group").args(&["fold", "unfold"])),
        )
        .subcommand(
            Command::new("monitor")
                .about("acces to qemu monitor")
                .arg(Arg::new("command").long("command").short('c'))
                .arg(Arg::new("NAME"))
                .arg(
                    Arg::new("names")
                        .long("names")
                        .short('n')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("parents")
                        .long("parents")
                        .short('p')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("tags")
                        .long("tags")
                        .short('t')

                        .num_args(1..),
                ),
        )
        .subcommand(
            Command::new("remove")
                .about("remove virtual machines")
                .visible_alias("rm")
                .arg(Arg::new("force").long("force").short('f').action(ArgAction::SetTrue))
                .arg(Arg::new("verbose").long("verbose").short('v').action(ArgAction::SetTrue))
                .arg(Arg::new("interactive").long("interactive").short('i').action(ArgAction::SetTrue))
                .arg(Arg::new("NAME"))
                .arg(
                    Arg::new("names")
                        .long("names")
                        .short('n')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("parents")
                        .long("parents")
                        .short('p')

                        .num_args(1..),
                )
                .arg(
                    Arg::new("tags")
                        .long("tags")
                        .short('t')

                        .num_args(1..),
                ),
        )
        .subcommand(
            Command::new("get-file")
                .about("show embedded file")
                .arg(Arg::new("path").required(true)),
        )
        .subcommand(Command::new("completion").about("show completion for specified shell").arg(
            Arg::new("SHELL").help("generate completions").required(true).value_parser([
                "bash",
                "elvish",
                "fish",
                "powershell",
                "zsh",
            ]),
        ))
}
