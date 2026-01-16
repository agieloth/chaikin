use macroquad::prelude::*;

// Structure pour représenter un point 2D
#[derive(Clone, Copy, Debug)]
struct Point {
    x: f32,
    y: f32,
}

#[macroquad::main("Chaikin's Algorithm")]
async fn main() {
    // Vecteur pour stocker tous les points placés par l'utilisateur
    let mut control_points: Vec<Point> = Vec::new();

    loop {
        // ========================================
        // 1. GESTION DES ENTRÉES
        // ========================================

        // Détecter le clic gauche de la souris
        if is_mouse_button_pressed(MouseButton::Left) {
            // Récupérer la position de la souris
            let (mouse_x, mouse_y) = mouse_position();
            
            // Créer un nouveau point et l'ajouter à la liste
            let new_point = Point {
                x: mouse_x,
                y: mouse_y,
            };
            control_points.push(new_point);
            
            // Afficher dans la console (pour debug)
            println!("Point ajouté : ({:.1}, {:.1}) - Total: {} points", 
                     mouse_x, mouse_y, control_points.len());
        }

        // Quitter avec Escape
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        // ========================================
        // 2. DESSIN
        // ========================================

        // Effacer l'écran avec une couleur de fond sombre
        clear_background(Color::from_rgba(20, 20, 30, 255));

        // Afficher les instructions en haut de l'écran
        draw_text(
            "Chaikin's Algorithm - Version 1",
            20.0,
            30.0,
            25.0,
            WHITE,
        );
        
        draw_text(
            "Clic Gauche: Placer un point | Escape: Quitter",
            20.0,
            60.0,
            18.0,
            GRAY,
        );

        // Afficher le nombre de points
        let points_text = format!("Points placés: {}", control_points.len());
        draw_text(
            &points_text,
            20.0,
            90.0,
            20.0,
            GREEN,
        );

        // ========================================
        // 3. DESSINER LES POINTS
        // ========================================

        // Pour chaque point placé
        for point in &control_points {
            // Dessiner un cercle rouge autour du point
            draw_circle(
                point.x,      // Position X
                point.y,      // Position Y
                8.0,          // Rayon du cercle
                RED,          // Couleur
            );
            
            // Dessiner un petit point blanc au centre (pour plus de précision)
            draw_circle(
                point.x,
                point.y,
                2.0,
                WHITE,
            );
        }

        // Si on a au moins 2 points, dessiner des lignes entre eux
        if control_points.len() >= 2 {
            for i in 0..control_points.len() - 1 {
                let p1 = control_points[i];
                let p2 = control_points[i + 1];
                
                // Ligne fine grise entre les points
                draw_line(
                    p1.x,
                    p1.y,
                    p2.x,
                    p2.y,
                    1.0,          // Épaisseur
                    DARKGRAY,     // Couleur
                );
            }
        }

        // ========================================
        // 4. ATTENDRE LA PROCHAINE FRAME
        // ========================================
        next_frame().await
    }
}