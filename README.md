# Topi
Topi est un framework rust visant à simplifier le développement de jeux vidéos et d'applications graphiques avec la sdl2. Son but est d'être léger tout en donnant accès à suffisemment d'outils pour être ûtile à ceux qui l'utilise.

Il s'agit surtout d'un projet éducatif, l'objectif est pour moi de pouvoir l'utiliser et faire mes projets avec sans avoir à réécrire la même logique en boucle pour la gestion de la fenêtre etc... à chaques nouveaux projets.

## Installation
> [!NOTE]
> Topi est développé pour le système linux, aussi il a conçu et testé pour lui et non Windows ou MacOs, cependant, il n'est pas dépendant de l'architecture sur laquelle on l'utilise donc cargo devrait compiler correctement pour ces plateformes du moment que vous avez les bonnes dépendances sur votre système.

Pour l'instant, aucune version binaire précompilée n'est disponible, aucune version téléchargeable via cargo ou luarocks non plus, il faut donc en compiler une à partir de cargo.

Pour pouvoir compiler, les dépendances suivantes sont nécessaires à avoir sur votre système: `cargo`, `sdl2`, `sdl2-ttf` et `sdl2-image`.

### Rust
Pour utiliser l'api rust, vous devez cloner ce dépôt puis, dans le projet dans lequel vous voulez l'utiliser, vous rajouter la ligne suivante au `Cargo.toml`.

```toml
[dependencies]
topi = { path = "chemin vers le répertoire de topi." }
```

### Lua
Pour utiliser l'api lua, il faut d'abord compiler la librairie dynamique via `cargo build --release` puis de récupérer le fichier `libtopi_lua.so` dans le répertoire `target/release` avant de le renommer en `topi.so` puis de le mettre dans le même répertoire que votre code lua.

```bash
cargo build --release
mv target/release/libtopi_lua.so topi.so
```

De plus, pour bénéficier de l'intellisense de lua-language-server, vous pouver utiliser le fichier de déclaration des types de topi pour lua dans `topi_lua/stubs/topi.lua`.

## Comment l'utiliser ?
Vous pouvez lire le tutoriel sur comment écrire le programme hello world [ici](https://github.com/NoePoirier5327/topi/blob/main/tutorial.md) ou lire les documentations de l'api pour le langage que vous voulez utiliser (`cargo doc` pour rust et `topi_lua/stubs/topi.lua` pour lua).

## Ce qui pourrait arriver dans le futur ?
Bien que la version actuelle de topi me convienne, il est encore en développement, ainsi, les fonctionnalitées suivantes risques d'arriver dans ses prochaines mises-à-jour:
* Moteur physique par héritage d'interfaces (rust et lua) avec des Kinematic body et des statics body.
* Structures pour la manipulation de tilemap vue du dessus et vue isométrique avec des tuiles texturées ou non.
* Structures pour la manipulation d'environnements en raycasting.
* Manipulation des fichiers audio.
* Manipulation des mannettes.
* Manipulation de la roue de la souris.
