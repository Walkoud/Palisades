// Point d'entrée du binaire Palisades.
// Déclare les modules et lance app::run(). Aucune logique ici.

mod app;
mod core;
mod gadgets;
mod icons;
mod net;
mod platform;
mod window;

fn main() {
    app::run();
}
