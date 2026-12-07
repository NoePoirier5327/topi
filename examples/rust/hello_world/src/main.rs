//! Fichier contenant le code du tutoriel de topi pour rust.

// Dimensions de la fenêtre de jeu.
const WINDOW_WIDTH: u32 = 600;
const WINDOW_HEIGHT: u32 = 600;

fn main() {
    topi::App::new(                     // On construit une nouvelle fenêtre pour l'application.
        "Example - Hello World!",       // Titre de la nouvelle fenêtre.
        WINDOW_WIDTH, WINDOW_HEIGHT,    // Dimensions de la nouvelle fenêtre.
        App { btn_pressed: false }      // Instance sur la logique de l'application qu'on veut créer.
    ).run();                            // On lance l'application.
}

/// Structure contenant la nouvelle application.
struct App {
    btn_pressed: bool
}

/// Interface vers une fenêtre de topi.
impl topi::AppLogic for App {
    /// Fonction de mise à jour de la logique de l'application courante.
    ///
    /// # Arguments
    /// * `dt` delta time de la fenêtre sous-jacente à cette application sous forme de secondes.
    /// * `ctxt` contexte d'exécution de la fenêtre sous-jacente à l'application courante.
    fn update(&mut self, _dt: f64, ctxt: &mut topi::AppContext) {
        // On mobilise les entrées de la fenêtre.
        let input = ctxt.input.borrow();

        // Puis, on vérifie si l'utilisateur appuie une touche de la souris.
        self.btn_pressed = input.is_any_mouse_button_held();
    }

    /// Fonction de mise à jour de l'affichage de la fenêtre de l'application courante.
    ///
    /// # Argument
    /// * `renderer` contexte de rendue à partir duquel on affiche des choses sur la fenêtre de l'application.
    fn display(&self, renderer: &mut topi::RenderContext) {
        // Si l'utilisateur maintient un bouton de la souris, on affiche la fenêtre en vert.
        // Sinon, on l'affiche en rouge.
        renderer.set_draw_color(if self.btn_pressed { &topi::types::color::GREEN } else { &topi::types::color::RED });

        // On affiche alors un rectangle (de la couleur chargée précédemment) prenant toute la
        // taille de la fenêtre.
        renderer.draw_rect(0, 0, WINDOW_WIDTH, WINDOW_HEIGHT);
    }
}
