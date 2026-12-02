//! `channel-tool`: makes and checks what a daygic plugin channel publishes (ADR 0037 in daygic).
//! It packs signed plugin packages, puts released packages into the channel index, signs the
//! index, and verifies all of it as daygic does. The private key is only ever read from the
//! `CHANNEL_SIGNING_KEY` environment variable.

mod features;
mod integrations;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

/// Makes and checks a daygic plugin channel.
#[derive(Debug, Parser)]
#[command(name = "channel-tool", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Makes the channel's key pair. Keep the private key file outside every repository.
    Keygen {
        /// Where the private key goes.
        #[arg(long)]
        private: PathBuf,
        /// Where the public key goes.
        #[arg(long)]
        public: PathBuf,
    },
    /// Packs a plugin app into `<id>-<version>.daygic-plugin`, signed with CHANNEL_SIGNING_KEY.
    Pack {
        /// The plugin folder, with plugin.json and Cargo.toml.
        plugin: PathBuf,
        /// The component; by default the one cargo built for the plugin crate.
        #[arg(long)]
        wasm: Option<PathBuf>,
        /// Where the package goes.
        #[arg(long, default_value = "dist/plugins")]
        out: PathBuf,
    },
    /// Puts a released package into the channel index, as its newest version.
    SetPackage {
        /// The channel's index.json.
        #[arg(long, default_value = "channel/index.json")]
        index: PathBuf,
        /// The package file.
        #[arg(long)]
        package: PathBuf,
        /// The HTTPS address it is downloaded from.
        #[arg(long)]
        url: String,
        /// The publisher's public key file.
        #[arg(long, default_value = "channel/keys/talogic.pub")]
        public_key: PathBuf,
    },
    /// Signs the channel index with CHANNEL_SIGNING_KEY (writes index.json.sig).
    SignIndex {
        /// The channel's index.json.
        #[arg(long, default_value = "channel/index.json")]
        index: PathBuf,
    },
    /// Verifies the signed index and any packages against the public key.
    Verify {
        /// The channel's index.json, next to its .sig.
        #[arg(long, default_value = "channel/index.json")]
        index: PathBuf,
        /// The channel's public key file.
        #[arg(long, default_value = "channel/keys/talogic.pub")]
        public_key: PathBuf,
        /// Package files to verify too.
        packages: Vec<PathBuf>,
    },
}

fn run(command: Command) -> Result<String, String> {
    match command {
        Command::Keygen { private, public } => {
            features::keys::run_keygen(&private, &public).map(|key| format!("public key: {key}"))
        }
        Command::Pack { plugin, wasm, out } => {
            features::packages::run_pack(&plugin, wasm.as_deref(), &out)
                .map(|packed| format!("{} sha256 {}", packed.path.display(), packed.sha256))
        }
        Command::SetPackage {
            index,
            package,
            url,
            public_key,
        } => features::index::run_set_package(&index, &package, &url, &public_key),
        Command::SignIndex { index } => features::index::run_sign_index(&index),
        Command::Verify {
            index,
            public_key,
            packages,
        } => {
            let packages: Vec<&std::path::Path> = packages.iter().map(PathBuf::as_path).collect();
            features::index::run_verify(&index, &public_key, &packages)
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("channel-tool: {why}");
            ExitCode::FAILURE
        }
    }
}
