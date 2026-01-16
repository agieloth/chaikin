use macroquad::prelude::*;
use crate::app_state::AppState;
use crate::point::Point;

/// Dessine l'interface utilisateur complète
pub fn draw_ui(state: &AppState) {
    // Effacer l'écran
    clear_background(Color::from_rgba(20, 20, 30, 255));

    // Dessiner les différents éléments
    draw_header(state);
    draw_status(state);
    
    if state.animation_running {
        draw_progress_bar(state);
        draw_current_curve(state);
    }
    
    draw_control_lines(&state.control_points);
    draw_control_points(&state.control_points);
    draw_legend();
}

/// Dessine l'en-tête avec le titre et les instructions
fn draw_header(state: &AppState) {
    draw_text(
        "Chaikin's Algorithm - Animation",
        20.0,
        30.0,
        25.0,
        WHITE,
    );
    
    let instructions = if state.animation_running {
        "Animation en cours... | Escape: Quitter"
    } else {
        "Clic: Placer | Entrée: Animer | Escape: Quitter"
    };
    
    draw_text(
        instructions,
        20.0,
        60.0,
        18.0,
        GRAY,
    );
}

/// Dessine le statut (nombre de points, étape actuelle)
fn draw_status(state: &AppState) {
    if state.animation_running {
        let status = format!(
            "Étape {}/{} | Points: {} → {}",
            state.current_step,
            state.computed_steps.len() - 1,
            state.control_points.len(),
            state.get_current_curve_point_count()
        );
        draw_text(&status, 20.0, 90.0, 20.0, GREEN);
    } else {
        let status = format!(
            "Points placés: {} | Appuyez sur Entrée",
            state.control_points.len()
        );
        draw_text(&status, 20.0, 90.0, 20.0, YELLOW);
    }
}

/// Dessine la barre de progression
fn draw_progress_bar(state: &AppState) {
    let bar_x = 20.0;
    let bar_y = 100.0;
    let bar_width = 300.0;
    let bar_height = 10.0;
    
    let progress = state.get_step_progress();
    
    // Fond de la barre (gris foncé)
    draw_rectangle(bar_x, bar_y, bar_width, bar_height, DARKGRAY);
    
    // Progression (vert)
    draw_rectangle(bar_x, bar_y, bar_width * progress, bar_height, GREEN);
    
    // Contour
    draw_rectangle_lines(bar_x, bar_y, bar_width, bar_height, 2.0, WHITE);
}

/// Dessine la courbe actuelle de l'animation
fn draw_current_curve(state: &AppState) {
    if let Some(curve) = state.get_current_curve() {
        // Calculer la couleur en fonction de l'étape
        let step_ratio = state.current_step as f32 / 7.0;
        let curve_color = Color::new(
            1.0,           // Rouge fixe
            step_ratio,    // Vert augmente
            step_ratio,    // Bleu augmente
            1.0,           // Alpha
        );
        
        // Dessiner les segments de la courbe
        for i in 0..curve.len() - 1 {
            let p1 = curve[i];
            let p2 = curve[i + 1];
            
            draw_line(
                p1.x,
                p1.y,
                p2.x,
                p2.y,
                2.5,
                curve_color,
            );
        }
        
        // Dessiner les points de la courbe
        for point in curve {
            draw_circle(point.x, point.y, 1.5, curve_color);
        }
    }
}

/// Dessine les lignes entre les points de contrôle
fn draw_control_lines(control_points: &[Point]) {
    if control_points.len() < 2 {
        return;
    }

    for i in 0..control_points.len() - 1 {
        let p1 = control_points[i];
        let p2 = control_points[i + 1];
        
        draw_line(
            p1.x,
            p1.y,
            p2.x,
            p2.y,
            1.0,
            DARKGRAY,
        );
    }
}

/// Dessine les points de contrôle (cercles rouges)
fn draw_control_points(control_points: &[Point]) {
    for point in control_points {
        // Cercle rouge
        draw_circle(point.x, point.y, 8.0, RED);
        
        // Point blanc au centre
        draw_circle(point.x, point.y, 2.0, WHITE);
    }
}

/// Dessine la légende en bas à droite
fn draw_legend() {
    let legend_x = screen_width() - 250.0;
    let legend_y = screen_height() - 100.0;
    
    draw_text("Légende:", legend_x, legend_y, 18.0, WHITE);
    
    // Point rouge
    draw_circle(legend_x + 10.0, legend_y + 20.0, 6.0, RED);
    draw_text("Points de contrôle", legend_x + 25.0, legend_y + 25.0, 16.0, GRAY);
    
    // Ligne colorée
    draw_line(
        legend_x + 10.0,
        legend_y + 40.0,
        legend_x + 30.0,
        legend_y + 40.0,
        2.5,
        WHITE
    );
    draw_text("Courbe lissée", legend_x + 35.0, legend_y + 45.0, 16.0, GRAY);
}