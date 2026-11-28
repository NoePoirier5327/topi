//! Fichier principal de la librairie topi.
//! Il réexporte uniquement les éléments visibles de l'api (RenderManager, App constructor etc ...).

// Dépendances externes.
extern crate sdl2;
use sdl2::{EventPump, event::Event, mouse::MouseButton};
use std::rc::Rc;
use std::cell::RefCell;

// Modules de la librairie.
mod render;
mod input;
mod resource;
pub mod toolkit;
pub mod types;

// Dépendances internes.
use resource::ResourceManager;
use input::InputManager;

// Exports externes.
pub use render::RenderContext;
pub use input::{InputContext, keycode};

/// Réprésente l'instance d'une application générée par topi.
pub struct App {
    renderer: RenderContext,
    ctxt: AppContext,
    _resource: Rc<ResourceManager>,
    event_pump: EventPump,
    game_object: Box<dyn AppLogic>,
}

impl App {
    /// Construit une nouvelle fenêtre de jeu.
    ///
    /// # Arguments
    /// * `title` titre de la nouvelle fenêtre de jeu.
    /// * `width` largeur de la nouvelle fenêtre de jeu.
    /// * `height` hauteur de la nouvelle fenêtre de jeu.
    /// * `game_object` logique de jeu interne à la nouvelle application.
    ///
    /// # Return
    /// Instance vers la nouvelle fenêtre de jeu.
    pub fn new<G: AppLogic + 'static>(title: &str, width: u32, height: u32, game_object: G) -> Self {
        // On initialise la sdl2.
        let sdl_context = sdl2::init().expect("Failed to load sdl2 context.");
        let video_subsystem = sdl_context.video().expect("Failed to init the sdl2 video subsystem.");

        // On créer la nouvelle fenêtre.
        let window = video_subsystem
            .window(title, width, height)
            .position_centered()
            .allow_highdpi()
            .build()
            .expect("Failed to open the app window.");

        // Puis la nouvelle surface de rendue.
        let mut canvas = window
            .into_canvas()
            .present_vsync()
            .build()
            .expect("Failed to create sdl2 render canvas.");

        // On active les couleurs transparentes.
        canvas.set_blend_mode(sdl2::render::BlendMode::Blend);

        let resource = Rc::new(ResourceManager::new());

        Self {
            renderer: render::new_render_context(canvas, width, height, resource.clone()),
            ctxt: AppContext::new(),
            _resource: resource,
            event_pump: sdl_context.event_pump().expect("Failed to create sdl2 event pump."),
            game_object: Box::new(game_object),
        }
    }

    /// Modifie la limite de framerate d'application courante, par défaut, elle est à 60.
    #[inline]
    pub fn set_framerate_limit(&mut self, framerate_limit: f64) {
        self.ctxt.framerate_limit = framerate_limit;
    }

    /// Lance la boucle de jeu.
    pub fn run(&mut self) {
        let mut last_tick = std::time::Instant::now();

        'running: loop {
            // On commence par vérifier si l'utilisateur a envoyé un signal de fin de tâche,
            // si oui, alors on arrête la boucle de jeu.
            if self.ctxt.kill_signal_sent() {
                break 'running;
            }

            // Calcul du delta time.
            let max_dt = 1f64 / self.ctxt.framerate_limit;
            let target_frame_time = std::time::Duration::from_secs_f64(max_dt);

            let frame_start = std::time::Instant::now();

            let mut last_kb_input = '\0';
            let mut mouse_pos = self.ctxt.input.borrow().get_mouse_pos();
            let mut mouse_left_click = self.ctxt.input.borrow().is_left_mouse_button_held();
            let mut mouse_right_click = self.ctxt.input.borrow().is_right_mouse_button_held();
            for event in self.event_pump.poll_iter() {
                match event {
                    Event::Quit { .. } => break 'running,

                    Event::TextInput { text, .. } => last_kb_input = text.chars().next().unwrap_or('\0'),

                    Event::MouseMotion { x, y, .. } => mouse_pos = types::point::Point2i::new(x, y),

                    Event::MouseButtonDown { mouse_btn, .. } => {
                        match mouse_btn {
                            MouseButton::Left => mouse_left_click = true,
                            MouseButton::Right => mouse_right_click = true,
                            _ => {}
                        }
                    }

                    Event::MouseButtonUp { mouse_btn, .. } => {
                        match mouse_btn {
                            MouseButton::Left => mouse_left_click = false,
                            MouseButton::Right => mouse_right_click = false,
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }

            let current_tick = std::time::Instant::now();
            let dt = current_tick.duration_since(last_tick);
            last_tick = current_tick;

            let mut dt_seconds = dt.as_secs_f64();
            if dt_seconds > max_dt {
                dt_seconds = max_dt;
            }

            // On met à jour les buffers d'entrées utilisateur.
            input::update_input_manager(
                &mut self.ctxt.input.borrow_mut(),
                last_kb_input,
                mouse_pos,
                mouse_left_click,
                mouse_right_click
            );

            // On lance le code utilisateur de mise à jour.
            self.game_object.update(dt_seconds, &mut self.ctxt);

            // On lance le code utilisateur d'affichage.
            self.game_object.display(&mut self.renderer);

            render::update_render_context(&mut self.renderer);

            // Limite de l'exécution en fonction du delta time.
            let frame_duration = frame_start.elapsed();
            if frame_duration < target_frame_time {
                std::thread::sleep(target_frame_time - frame_duration);
            }
        }
    }
}

/// Instance de la logique de jeu associée à une instance de App.
pub trait AppLogic {
    /// Interface de mise à jour de la logique de jeu interne.
    ///
    /// # Argument
    /// * `dt` delta time courant à l'instance App sous-jacente.
    /// * `ctxt` contexte d'exécution associé à l'instance de App sous-jacente.
    fn update(&mut self, dt: f64, ctxt: &mut AppContext);

    /// Interface d'affichage du jeu courant.
    ///
    /// # Argument
    /// * `renderer` gestionnaire d'affichage de topi.
    fn display(&self, renderer: &mut RenderContext);
}

/// Contexte d'exécution attaché à une instance de App.
/// Est accessible à l'utilisateur depuis l'interface update de AppLogic.
/// Interface le gestionnaire des entrées mais aussi celui des contenus audio, des événements de
/// fenêtre etc...
// NOTE Le `RenderContext` est disjoint au `AppContext` pour des raisons de compartimentation du
// code utilisateur produit.
pub struct AppContext {
    /// Gestionnaire des entrées attaché au contexte de l'application courante.
    pub input: InputContext,

    /// Drapeau de fermeture de l'instance de `App` sous-jacente.
    kill_signal: bool,

    /// taux de rafraichissement d'image cible de l'application.
    framerate_limit: f64
}

impl AppContext {
    /// Construit et renvoie un nouveau contexte d'exécution pour `App`.
    fn new() -> Self {
        Self {
            input: Rc::new(RefCell::new(input::new_input_manager())),
            kill_signal: false,
            framerate_limit: 60f64
        }
    }

    /// Envoie un signal de fin de tâche à l'App sous-jacente au contexte qu'on manipule.
    #[inline]
    pub fn send_kill_signal(&mut self) {
        self.kill_signal = true;
    }

    /// Modifie la limite de framerate d'application courante, par défaut, elle est à 60.
    #[inline]
    pub fn set_framerate_limit(&mut self, framerate_limit: f64) {
        assert!(framerate_limit.is_finite() && framerate_limit > 0f64, "The framerate limit should be strictly positive and finite.");
        self.framerate_limit = framerate_limit;
    }

    /// Vérifie si le signal de fin de tâche pour l'application à été envoyé.
    #[inline]
    fn kill_signal_sent(&self) -> bool {
        self.kill_signal
    }
}
