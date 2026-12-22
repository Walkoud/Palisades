// Point d'entrée du binaire Palisades.
// Déclare les modules et lance app::run(). Aucune logique ici.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![recursion_limit = "1024"]

mod app;
mod core;
mod gadgets;
mod i18n;
mod icons;
mod net;
mod platform;
mod window;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let create_only = args.iter().any(|a| a == "--create-container");
    if !create_only {
        // Instance unique : un deuxième lancement normal quitte tout de suite ;
        // `--restart` (bouton Restart du dashboard) attend que l'ancienne meure.
        let restart = args.iter().any(|a| a == "--restart");
        if !platform::instance::acquire_single_instance(restart) {
            return;
        }
        platform::instance::install_crash_log();
    }
    app::run();
}
