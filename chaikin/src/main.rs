// Déclaration des modules
mod point;
mod chaikin;
mod app_state;
mod renderer;

use macroquad::prelude::*;
use app_state::AppState;

/// Point d'entrée de l'application
#[macroquad::main("Chaikin's Algorithm")]
async fn main() {
    // Initialiser l'état de l'application
    let mut state = AppState::new();

    // Boucle principale du jeu
    loop {
        // ========================================
        // 1. GESTION DES ENTRÉES
        // ========================================
        handle_input(&mut state);

        // ========================================
        // 2. MISE À JOUR DE L'ÉTAT
        // ========================================
        state.update_animation(get_frame_time());

        // ========================================
        // 3. RENDU
        // ========================================
        renderer::draw_ui(&state);

        // Attendre la prochaine frame
        next_frame().await
    }
}

/// Gère toutes les entrées utilisateur (souris et clavier)
fn handle_input(state: &mut AppState) {
    // Clic gauche : ajouter un point (seulement si l'animation n'est pas active)
    if is_mouse_button_pressed(MouseButton::Left) && !state.animation_running {
        let (x, y) = mouse_position();
        state.add_control_point(x, y);
    }

    // Touche Entrée : lancer l'animation
    if is_key_pressed(KeyCode::Enter) {
        handle_animation_start(state);
    }

    // Touche Escape : quitter
    if is_key_pressed(KeyCode::Escape) {
        std::process::exit(0);
    }
}

/// Gère le démarrage de l'animation
fn handle_animation_start(state: &mut AppState) {
    let num_points = state.control_points.len();

    if num_points >= 2 {
        println!("🎬 Lancement de l'animation Chaikin avec {} points...", num_points);
        
        // Calculer toutes les étapes de Chaikin
        let computed_steps = chaikin::compute_steps(&state.control_points, 7);
        
        // Afficher les informations sur les étapes
        for (i, step) in computed_steps.iter().enumerate() {
            println!("   Étape {} : {} points", i, step.len());
        }
        
        // Démarrer l'animation
        state.start_animation(computed_steps);
        
    } else if num_points == 1 {
        println!("⚠️  Un seul point : pas de courbe à animer");
    } else {
        println!("⚠️  Aucun point placé ! Cliquez pour placer des points.");
    }
}