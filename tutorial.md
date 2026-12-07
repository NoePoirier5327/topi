# Tutoriel
Ce tutoriel a pour but de vous montrer comment fonctionne l'api de topi en rust et en lua à travers la création du programme d'exemple `hello_world`.

>[!Important]
>Ce tutoriel n'est pas exhaustif, donc n'hésitez pas à consulter la doc du langage à partir duquel vous avez décidé de l'utiliser (`cargo doc` pour rust et le stub `topi.lua` pour lua).

## Rust
En rust, pour ouvrir une fenêtre avec topi, vous avez besoin de la structure `topi::App` et notemment de son constructeur `new` prenant en paramètre un titre sous forme de chaine de caractères, des dimensions sous forme d'entiers non signés et une instance d'une structure implémentant le trait `topi::AppLogic`.

L'ouverture d'une fenêtre pour notre Hello World serait alors la suivante:
```rust
topi::App::new(
  "Hello World!",              // Titre de la fenêtre.
  WINDOW_WIDTH, WINDOW_HEIGHT, // Dimensions de la fenêtre.
  app_logic                    // Instance de la logique décrivant le comportement de notre nouvelle fenêtre.
)
```

Pour notre hello world, on veut pouvoir faire en sorte que l'utilisateur appuis sur sa souris et que, en fonction de s'il appuie ou non, la fenêtre s'illumine en vert ou en rouge.

On va donc créer une structure `App` implémentant notre trait `topi::AppLogic`. 

Celui-ci nécessite l'implémentation de deux interfaces, `update` et `display`. 
La première servant à la manipulation de la logique de l'application (manipulation des entrées, mettre à jour le jeu etc...) et la deuxième servant à l'affichage.
Elles sont toutes deux appelées à chaques nouvelle itération de la boucle de la fenêtre.

On a donc ce code ci pour l'instant:
```rust
struct App {
}

impl topi::AppLogic for App {
  fn update(&mut self, dt: f64, ctxt: &mut topi::AppContext) {}

  fn display(&self, renderer: &mut topi::RenderContext) {}
}
```

Pour manipuler les entrées claviers et souris de la fenêtre de jeu, le paramètre `ctxt` de `update` nous permet d'accéder à un champ `input` qui interface ces fonctionnalitées.
On peut donc récupérer le statut de la souris de la manière suivante:
```rust
struct App {
  /// Champ contenant le statut des boutons de la souris.
  btn_pressed: bool
}

impl topi::AppLogic for App {
  fn update(&mut self, dt: f64, ctxt: &mut topi::AppContext) {
    // On commence par emprunter le champ des entrées à ctxt.
    let input = ctxt.input.borrow();

    // Puis, on l'utilise pour vérifier qu'un bouton quelconque de la souris est maintenu par l'utilisateur.
    self.btn_pressed = input.is_any_mouse_button_held();
  }

  fn display(&self, renderer: &mut topi::RenderContext) {...}
}
```

Maintenant qu'on a récupéré l'état des boutons de la souris, affichons notre rectangle rouge ou vert.
Pour faire cela, l'interface `display` nous met à disposition un accès vers le contexte de rendu de la fenêtre.

On peut alors l'utiliser comme suit:
```rust
fn display(&self, renderer: &mut topi::RenderContext) {
  // Si l'utilisateur appuie sur un bouton de la souris, on charge la couleur vert dans le contexte de rendu,
  // sinon on charge la couleur rouge.
  if self.btn_pressed {
    renderer.set_draw_color(&topi::types::color::GREEN);
  }
  else {
    renderer.set_draw_color(&topi::types::color::RED);
  }

  // Puis on affiche un rectangle de la taille de la fenêtre sur cette dernière.
  // A noter que la couleur chargée précédemment via set_draw_color sera celle utilisée pour afficher le rectangle.
  renderer.draw_rect(0, 0, WINDOW_WIDTH, WINDOW_HEIGHT);
}
```

Enfin, on peut instancier un nouveau App dans l'appel à `topi::App` puis le lancer avec sa méthode `run`.

```rust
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
```

## Lua
