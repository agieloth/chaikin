use crate::point::Point;

/// Durée d'affichage de chaque étape de l'animation (en secondes)
pub const STEP_DURATION: f32 = 0.5;

/// État global de l'application
pub struct AppState {
    /// Points de contrôle placés par l'utilisateur
    pub control_points: Vec<Point>,
    
    /// Toutes les étapes calculées de l'algorithme de Chaikin
    pub computed_steps: Vec<Vec<Point>>,
    
    /// L'animation est-elle en cours ?
    pub animation_running: bool,
    
    /// Étape actuelle de l'animation (0 à 7)
    pub current_step: usize,
    
    /// Timer pour gérer la progression entre les étapes
    pub step_timer: f32,
}

impl AppState {
    /// Crée un nouvel état d'application vide
    pub fn new() -> Self {
        AppState {
            control_points: Vec::new(),
            computed_steps: Vec::new(),
            animation_running: false,
            current_step: 0,
            step_timer: 0.0,
        }
    }

    /// Ajoute un point de contrôle à la position donnée
    pub fn add_control_point(&mut self, x: f32, y: f32) {
        self.control_points.push(Point::new(x, y));
        println!("Point ajouté : ({:.1}, {:.1}) - Total: {} points", 
                 x, y, self.control_points.len());
    }

    /// Démarre l'animation avec les points de contrôle actuels
    pub fn start_animation(&mut self, computed_steps: Vec<Vec<Point>>) {
        self.computed_steps = computed_steps;
        self.animation_running = true;
        self.current_step = 0;
        self.step_timer = 0.0;
        
        println!("✅ Animation démarrée ! {} étapes calculées", self.computed_steps.len());
    }

    /// Met à jour le timer de l'animation
    /// 
    /// # Arguments
    /// 
    /// * `delta_time` - Temps écoulé depuis la dernière frame (get_frame_time())
    pub fn update_animation(&mut self, delta_time: f32) {
        if !self.animation_running || self.computed_steps.is_empty() {
            return;
        }

        self.step_timer += delta_time;

        // Si le temps est écoulé, passer à l'étape suivante
        if self.step_timer >= STEP_DURATION {
            self.current_step += 1;
            self.step_timer = 0.0;

            // Boucle infinie : recommencer après la dernière étape
            if self.current_step >= self.computed_steps.len() {
                self.current_step = 0;
                println!("🔄 Animation redémarre...");
            }
        }
    }

    /// Retourne la courbe actuelle à afficher
    pub fn get_current_curve(&self) -> Option<&Vec<Point>> {
        if self.animation_running && !self.computed_steps.is_empty() {
            Some(&self.computed_steps[self.current_step])
        } else {
            None
        }
    }

    /// Retourne le ratio de progression dans l'étape actuelle (0.0 à 1.0)
    pub fn get_step_progress(&self) -> f32 {
        self.step_timer / STEP_DURATION
    }

    /// Retourne le nombre de points dans la courbe actuelle
    pub fn get_current_curve_point_count(&self) -> usize {
        self.get_current_curve()
            .map(|curve| curve.len())
            .unwrap_or(0)
    }

    /// Vérifie si on peut démarrer l'animation
    pub fn can_start_animation(&self) -> bool {
        self.control_points.len() >= 2
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}