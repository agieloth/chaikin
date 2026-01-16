use crate::point::Point;

/// Effectue une itération de l'algorithme de Chaikin sur un ensemble de points.
/// 
/// Pour chaque segment AB, crée deux nouveaux points :
/// - Q à 25% du segment (plus proche de A)
/// - R à 75% du segment (plus proche de B)
/// 
/// Les points d'extrémité sont toujours conservés.
pub fn chaikin_iteration(points: &[Point]) -> Vec<Point> {
    // Cas spéciaux : moins de 2 points
    if points.len() < 2 {
        return points.to_vec();
    }

    let mut new_points = Vec::new();
    
    // Garder le premier point (extrémité)
    new_points.push(points[0]);

    // Pour chaque segment entre points consécutifs
    for i in 0..points.len() - 1 {
        let a = points[i];
        let b = points[i + 1];

        // Q = point à 25% du segment (0.75*A + 0.25*B)
        let q = Point {
            x: 0.75 * a.x + 0.25 * b.x,
            y: 0.75 * a.y + 0.25 * b.y,
        };

        // R = point à 75% du segment (0.25*A + 0.75*B)
        let r = Point {
            x: 0.25 * a.x + 0.75 * b.x,
            y: 0.25 * a.y + 0.75 * b.y,
        };

        new_points.push(q);
        new_points.push(r);
    }

    // Garder le dernier point (extrémité)
    new_points.push(points[points.len() - 1]);

    new_points
}

/// Calcule toutes les étapes de l'algorithme de Chaikin.
/// 
/// Applique l'algorithme de manière itérative pour générer
/// des courbes de plus en plus lisses.
/// 
/// # Arguments
/// 
/// * `initial_points` - Les points de contrôle initiaux
/// * `num_steps` - Le nombre d'itérations à effectuer (typiquement 7)
/// 
/// # Returns
/// 
/// Un vecteur contenant toutes les étapes, où :
/// - `steps[0]` = points initiaux
/// - `steps[1]` = première itération
/// - `steps[n]` = n-ième itération
pub fn compute_steps(initial_points: &[Point], num_steps: usize) -> Vec<Vec<Point>> {
    let mut all_steps = Vec::new();
    
    // Étape 0 : points initiaux
    all_steps.push(initial_points.to_vec());

    // Calculer chaque étape successive
    for _ in 0..num_steps {
        let previous_step = all_steps.last().unwrap();
        let next_step = chaikin_iteration(previous_step);
        all_steps.push(next_step);
    }

    all_steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chaikin_iteration_two_points() {
        let points = vec![
            Point::new(0.0, 0.0),
            Point::new(100.0, 0.0),
        ];
        
        let result = chaikin_iteration(&points);
        
        // Devrait avoir 4 points : [A, Q, R, B]
        assert_eq!(result.len(), 4);
        assert_eq!(result[0].x, 0.0);    // A
        assert_eq!(result[1].x, 25.0);   // Q (25%)
        assert_eq!(result[2].x, 75.0);   // R (75%)
        assert_eq!(result[3].x, 100.0);  // B
    }

    #[test]
    fn test_chaikin_iteration_preserves_endpoints() {
        let points = vec![
            Point::new(10.0, 20.0),
            Point::new(50.0, 60.0),
            Point::new(90.0, 30.0),
        ];
        
        let result = chaikin_iteration(&points);
        
        // Les extrémités doivent être préservées
        assert_eq!(result[0].x, 10.0);
        assert_eq!(result[0].y, 20.0);
        assert_eq!(result[result.len() - 1].x, 90.0);
        assert_eq!(result[result.len() - 1].y, 30.0);
    }

    #[test]
    fn test_compute_steps() {
        let points = vec![
            Point::new(0.0, 0.0),
            Point::new(100.0, 100.0),
        ];
        
        let steps = compute_steps(&points, 3);
        
        // Devrait avoir 4 étapes (0, 1, 2, 3)
        assert_eq!(steps.len(), 4);
        
        // La première étape devrait être identique aux points initiaux
        assert_eq!(steps[0].len(), 2);
    }
}