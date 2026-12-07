--- @meta

--- @class Color manipule une couleur au format RGBA dans le moteur topi.
---
--- @field r integer quantitée de rouge dans la couleur total, 0 <= r <= 255.
--- @field g integer quantitée de vert dans la couleur total, 0 <= g <= 255.
--- @field b integer quantitée de bleu dans la couleur total, 0 <= b <= 255.
--- @field a integer taux de transparence de la couleur total, 0 <= a <= 255.
---
--- @field WHITE Color couleur blanche préfabriquée (255, 255, 255, 255).
--- @field BLACK Color couleur noir préfabriquée (0, 0, 0, 255).
--- @field RED Color couleur rouge préfabriquée (255, 0, 0, 255).
--- @field GREEN Color couleur verte préfabriquée (0, 255, 0, 255).
--- @field BLUE Color couleur bleue préfabriquée (0, 0, 255, 255).
--- @field ORANGE Color couleur orange préfabriquée ().
--- @field YELLOW Color couleur jaune préfabriquée ().
--- @field CYAN Color couleur cyan préfabriquée ().
--- @field PINK Color couleur rose préfabriquée ().
--- @field TRANSPARENT Color couleur transparente (0, 0, 0, 0).
local Color = {}
Color.__index = Color

--- Construit une nouvelle couleur avec les spécifications en paramètre.
--- Son format est le RGBA.
---
--- @param r integer quantitée de rouge dans la nouvelle couleur.
--- @param g integer quantitée de vert dans la nouvelle couleur.
--- @param b integer quantitée de bleu dans la nouvelle couleur.
--- @param a? integer taux de la nouvelle couleur, si omis, vaut 255.
---
--- @return Color Instance vers la nouvelle couleur.
function Color.new(r, g, b, a) end


--- @class Rect Manipule des rectangles entiers dans topi.
--- @field x integer position du bord gauche du rectangle.
--- @field y integer position du bord haut du rectangle.
--- @field w integer largeur du rectangle courant, w >= 0.
--- @field h integer hauteur du rectangle courant, h >= 0.
local Rect = {}
Rect.__index = Rect

--- Construit un nouveau rectangle avec les spécificitées en paramètre.
---
--- @param x integer position du bord gauche du nouveau rectangle.
--- @param y integer position du bord haut du nouveau rectangle.
--- @param w integer largeur du nouveau rectangle, w >= 0.
--- @param h integer hauteur du nouveau rectangle, h >= 0.
---
--- @return Rect Instance vers le nouveau rectangle.
function Rect.new(x, y, w, h) end


--- @class Point2i Point sur un plan cartésien défini sur les entiers.
--- @field x integer coordonnée en x du point courant.
--- @field y integer coordonnée en y du point courant.
local Point2i = {}
Point2i.__index = Point2i

--- Construit un nouveau point 2d.
--- @param x integer coordonnée en x du nouveau point.
--- @param y integer coordonnée en y du nouveau point.
--- @return Point2i instance vers le nouveau point.
function Point2i.new(x, y) end

--- Calcule la distance entre le point courant et celui en paramètre.
--- @param p Point2i point avec lequel on veut connaitre la distance entre le courant et lui.
--- @return number distance entre le point courant et celui en paramètre.
function Point2i:dist(p) end

--- Renvoie une chaine de caractère affichable représentant le point courant.
--- @return string chaine de caractère représentant le point courant.
function Point2i:__tostring() end


--- @class Point2f Point sur un plan cartésien défini sur les réels.
--- @field x number coordonnée en x du point courant.
--- @field y number coordonnée en y du point courant.
local Point2f = {}
Point2f.__index = Point2f

--- Construit un nouveau point 2d.
--- @param x number coordonnée en x du nouveau point.
--- @param y number coordonnée en y du nouveau point.
--- @return Point2f instance vers le nouveau point.
function Point2f.new(x, y) end

--- Calcule la distance entre le point courant et celui en paramètre.
--- @param p Point2f point avec lequel on veut connaitre la distance entre le courant et lui.
--- @return number distance entre le point courant et celui en paramètre.
function Point2f:dist(p) end

--- Renvoie une chaine de caractère affichable représentant le point courant.
--- @return string chaine de caractère représentant le point courant.
function Point2f:__tostring() end


--- @class Vector2D Vecteur en deux dimensions composés d'un 2-uplet de réels.
--- @field x number quantitée en x du vecteur courant.
--- @field y number quantitée en y du vecteur courant.
local Vector2D = {}
Vector2D.__index = Vector2D

--- Construit un nouveau vecteur avec les quantitées en paramètre.
--- @param x number quantitée en x du nouveau vecteur.
--- @param y number quantitée en y du nouveau vecteur.
--- @return Vector2D Instance vers le nouveau vecteur.
function Vector2D.new(x, y) end

--- Calcul et renvoie la norme du vecteur courant.
--- @return number norme du vecteur courant.
function Vector2D:magnitude() end

--- Calcul et renvoie la somme entre le vecteur courant et celui en paramètre.
--- @param v Vector2D vecteur avec lequel additionner le courant.
--- @return Vector2D Résultat de la somme entre le vecteur courant et celui en paramètre.
function Vector2D:__add(v) end

--- Calcul et renvoie la soustraction entre le vecteur courant et celui en paramètre.
--- @param v Vector2D vecteur avec lequel soustraire le courant.
--- @return Vector2D Résultat de la soustraction entre le vecteur courant et celui en paramètre.
function Vector2D:__sub(v) end

--- Calcul et renvoie la multiplication entre le vecteur courant et le scalaire en paramètre.
--- @param scal number scalaire avec lequel multiplier le vecteur courant.
--- @return Vector2D Résultat de la multiplication entre le vecteur courant et celui en paramètre.
function Vector2D:__mul(scal) end

--- Méta méthode sur l'affichage de l'instance courante.
--- @return string chaine de caractères représentant le vecteur courant.
function Vector2D:__tostring() end


--- @class types Interface d'accès aux types préfabriqués dans topi.
--- @field Color Color Interface vers la gestion des couleurs affichables dans topi.
--- @field Rect Rect Interface vers la gestion des rectangle dans topi.
--- @field Point2i Point2i Interface vers la gestion des points en deux dimensions composés d'entiers.
--- @field Point2f Point2f Interface vers la gestion des point en deux dimensions composés de réels.
--- @field Vector2D Vector2D Interface vers la gestion de vecteur en deux dimensions composés de réels.
local types = {}
types.__index = types


--- @class App interface vers l'application graphique de topi.
local App = {}
App.__index = App

--- Construit une nouvelle application graphique (fenêtre) appliquant la logique `logic` à son exécution.
--- Logic doit contenir une fonction `update` et une fonction `display` prenant respectivement en paramètre
--- un number (le delta time calculé en secondes) et un AppContext pour update et un RenderContext pour display.
---
--- @param title string Titre de la nouvelle fenêtre de jeu.
--- @param width integer Largeur de la nouvelle fenêtre de jeu, width >= 0.
--- @param height integer hauteur de la nouvelle fenêtre de jeu, height >= 0.
--- @param logic table instance vers la logique rattachée à la fenêtre de jeu.
---
--- @return App Instance de la nouvelle fenêtre de jeu.
function App.new(title, width, height, logic) end

--- Lance l'exécution du jeu, ne s'arrête pas tant que la fenêtre n'est pas fermée.
function App:run() end

--- Change le taux de rafraichissement d'image de la fenêtre sous-jacente.
--- @param framerateLimit number nouveau framerate de la fenêtre, framerateLimit > 0 && framerateLimit ~= NaN.
function App:setFramerateLimit(framerateLimit) end


--- @class RenderContext Interface sur la manipulation graphique de topi.
local RenderContext = {}
RenderContext.__index = RenderContext

--- Affiche un rectangle sur la fenêtre de jeu.
---
--- @param x integer coordonnée du bord gauche du rectangle à afficher.
--- @param y integer coordonnée du bord haut du rectangle à afficher.
--- @param width integer largeur du nouveau rectangle à afficher.
--- @param height integer hauteur du nouveau rectangle à afficher.
function RenderContext:drawRect(x, y, width, height) end

--- Affiche un cercle sur la fenêtre de jeu.
---
--- @param x integer coordonnée en x du centre du nouveau cercle.
--- @param y integer coordonnée en y du centre du nouveau cercle.
--- @param radius number rayon du nouveau cercle, radius >= 0.
function RenderContext:drawCircle(x, y, radius) end

--- Affiche une ligne sur la fenêtre de jeu.
---
--- @param x1 integer coordonnée en x de la première extrémitée de la nouvelle ligne.
--- @param y1 integer coordonnée en y de la première extrémitée de la nouvelle ligne.
--- @param x2 integer coordonnée en x de la seconde extrémitée de la nouvelle ligne.
--- @param y2 integer coordonnée en y de la seconde extrémitée de la nouvelle ligne.
--- @param thickness integer épaisseur de la nouvelle ligne.
function RenderContext:drawLine(x1, y1, x2, y2, thickness) end

--- Affiche un triangle quelconque aux sommets donnés par les coordonnées en paramètre.
---
--- @param x1 integer coordonnée en x du premier sommet.
--- @param y1 integer coordonnée en y du premier sommet.
--- @param x2 integer coordonnée en x du second sommet.
--- @param y2 integer coordonnée en y du second sommet.
--- @param x3 integer coordonnée en x du troisième sommet.
--- @param y3 integer coordonnée en y du troisième sommet.
function RenderContext:drawTriangle(x1, y1, x2, y2, x3, y3) end

--- Affiche un message texte sur la fenêtre de jeu.
--- Si aucune police n'est chargée, la fonction lève une erreur.
--- Utilisez `setFont` pour charger une police avant d'afficher du texte.
---
--- @param msg string message à afficher à la position en paramètre.
--- @param x integer coordonnée du bord gauche du texte à afficher.
--- @param y integer coordonnée du bord haut du texte à afficher.
function RenderContext:drawText(msg, x, y) end

--- Affiche une image sur la fenêtre de jeu.
--- Si l'image n'est pas accessible via `path`, la fonction lève une erreur.
--- Pour modifier l'échelle de rendue de l'image, utilisez la méthode `setImageScale`.
---
--- @param path string chemin vers l'image à afficher.
--- @param x integer position du bord gauche de l'image à afficher.
--- @param y integer position du bord haut de l'image à afficher.
function RenderContext:drawImage(path, x, y) end

--- Affiche une portion d'une image sur la fenêtre de jeu avec possibilitée de changer son échelle de rendue.
--- Si l'image n'est pas accessible via `path`, la fonction lève une erreur.
--- Pour modifier l'échelle de rendue de l'image, utilisez la méthode `setImageScale`.
---
--- @param path string chemin vers l'image à manipuler.
--- @param x integer position du bord gauche de l'image à afficher.
--- @param y integer position du bord haut de l'image à afficher.
--- @param target Rect rectangle ciblant la portion de l'image à afficher.
function RenderContext:drawImagePart(path, x, y, target) end

--- Modifie la couleur d'affichage principale.
--- @param color Color nouvelle couleur attribuée au renderer courant.
function RenderContext:setDrawColor(color) end

--- Modifie la couleur des bordures des objets affichés.
--- @param color Color nouvelle couleur attribuée au renderer courant.
function RenderContext:setStrokeColor(color) end

--- Modifie l'épaisseur de la bordure extérieur des objets affichés par topi.
--- @param strokeWeight integer nouvelle épaisseur de bordure, strokeWeight >= 0.
function RenderContext:setStrokeWeight(strokeWeight) end

--- Active le remplissage des formes.
function RenderContext:enableFilling() end

--- Désactive le remplissage des formes affichables par topi (seul la bordure des formes est affichée).
function RenderContext:disableFilling() end

--- Charge la police en paramètre dans le contexte de rendu pour pouvoir afficher du texte avec `drawText`.
---
--- @param fontPath string chemin vers la police à charger pour l'affichage.
--- @param fontSize integer taille de la police à l'affichage.
function RenderContext:setFont(fontPath, fontSize) end

--- Modifie l'échelle de rendue des images dans topi.
--- Si scale < 0 alors la méthode lève une erreur.
--- @param scale number nouvelle échelle de rendue pour l'affichage des images par topi, scale >= 0.
function RenderContext:setImageScale(scale) end


--- @class InputContext interface de manipulation des entrées sur la fenêtre de jeu (entrées claviers, souris, mannette etc...).
local InputContext = {}
InputContext.__index = InputContext

--- Vérifie que la touche en paramètre est maintenue par l'utilisateur.
--- @param key integer touche dont on veut vérifier si elle est maintenue, key >= 0.
--- @return boolean true si elle est maintenue, false sinon.
function InputContext:isKeyHeld(key) end

--- Vérifie que la touche en paramètre est pressée par l'utilisateur.
--- @param key integer touche dont on veut vérifier si elle est pressée, key >= 0.
--- @return boolean true si elle est pressée, false sinon.
function InputContext:isKeyPressed(key) end

--- Vérifie qu'une touche (n'importe laquelle) est maintenue par l'utilisateur.
--- @return boolean true si une touche est maintenue, false sinon.
function InputContext:isAnyKeyHeld() end

--- Vérifie qu'une touche (n'importe laquelle) est pressée par l'utilisateur.
--- @return boolean true si une touche est pressée, false sinon.
function InputContext:isAnyKeyPressed() end

--- Renvoie la dernière touche pressée par l'utilisateur sous forme de caractère.
--- @return string touche pressée par l'utilisateur.
function InputContext:getLastKbInput() end

--- Renvoie la position de la souris sur la fenêtre courante.
--- @return Point2i point correspondant à la position courante de la souris.
function InputContext:getMousePos() end

--- Vérifie que n'importe quelle touche de la souris est pressée.
--- @return boolean true elle a été pressée, false sinon.
function InputContext:isAnyMouseButtonClicked() end

--- Vérifie que la touche gauche de la souris est pressée.
--- @return boolean true elle l'a été, false sinon.
function InputContext:isLeftMouseButtonClicked() end

--- Vérifie que la touche droite de la souris est pressée.
--- @return boolean true elle l'a été, false sinon.
function InputContext:isRightMouseButtonClicked() end

--- Vérifie que n'importe quelle touche de la souris est maintenue.
--- @return boolean true elle l'est, false sinon.
function InputContext:isAnyMouseButtonHeld() end

--- Vérifie que la touche gauche de la souris est maintenue.
--- @return boolean true elle l'est, false sinon.
function InputContext:isLeftMouseButtonHeld() end

--- Vérifie que la touche droite de la souris est maintenue.
--- @return boolean true elle l'est, false sinon.
function InputContext:isRightMouseButtonHeld() end

--- Vérifie que la touche gauche de la souris a été relâchée.
--- @return boolean true elle l'a été, false sinon.
function InputContext:isLeftMouseButtonReleased() end

--- Vérifie que la touche droite de la souris a été relâchée.
--- @return boolean true elle l'a été, false sinon.
function InputContext:isRightMouseButtonReleased() end

--- Vérifie si les boutons de la souris qui était maintenus ont été relâchés.
--- @return boolean true un ou les deux boutons ont été relâché, false sinon.
function InputContext:isAnyMouseButtonReleased() end


--- @class AppContext contexte d'exécution derrière une instance de `App`, permet notemment de manipuler les entrées claviers.
--- @field input InputContext contexte de manipulation des entrées sur la fenêtre de jeu (clavier, souris, mannette etc...).
local AppContext = {}
AppContext.__index = AppContext

--- Modifie la limite de framerate courante à la fenêtre sous-jacente.
--- @param framerateLimit number nouveau framerate, framerateLimit > 0 et framerateLimit ~= NaN.
function AppContext:setFramerateLimit(framerateLimit) end

--- Ferme la fenêtre de jeu sous-jacente.
function AppContext:sendKillSignal() end


--- @class keycode Interface vers les touches (de clavier ou de manette) gérées par topi.
--- @field KEY_RETURN integer
--- @field KEY_ESCAPE integer
--- @field KEY_BACKSPACE integer
--- @field KEY_TAB integer
--- @field KEY_RSHIFT integer
--- @field KEY_LSHIFT integer
--- @field KEY_CAPSLOCK integer
--- @field KEY_SPACE integer
--- @field KEY_RCTRL integer
--- @field KEY_LCTRL integer
--- @field KEY_EXCLAM integer
--- @field KEY_AT integer
--- @field KEY_HASH integer
--- @field KEY_DOLLAR integer
--- @field KEY_PERCENT integer
--- @field KEY_CARET integer
--- @field KEY_AMPERSAND integer
--- @field KEY_ASTERISK integer
--- @field KEY_RPAREN integer
--- @field KEY_LPAREN integer
--- @field KEY_MINUS integer
--- @field KEY_UNDERSCORE integer
--- @field KEY_PLUS integer
--- @field KEY_EQUAL integer
--- @field KEY_RBRACKET integer
--- @field KEY_LBRACKET integer
--- @field KEY_SEMICOLON integer
--- @field KEY_COLON integer
--- @field KEY_SINGLEQUOTE integer
--- @field KEY_DOUBLEQUOTE integer
--- @field KEY_BACKQUOTE integer
--- @field KEY_COMMA integer
--- @field KEY_DOT integer
--- @field KEY_SLASH integer
--- @field KEY_BACKSLASH integer
--- @field KEY_LESS integer
--- @field KEY_GREATER integer
--- @field KEY_QUESTION integer
--- @field KEY_0 integer
--- @field KEY_1 integer
--- @field KEY_2 integer
--- @field KEY_3 integer
--- @field KEY_4 integer
--- @field KEY_5 integer
--- @field KEY_6 integer
--- @field KEY_7 integer
--- @field KEY_8 integer
--- @field KEY_9 integer
--- @field KEY_A integer
--- @field KEY_B integer
--- @field KEY_C integer
--- @field KEY_D integer
--- @field KEY_E integer
--- @field KEY_F integer
--- @field KEY_G integer
--- @field KEY_H integer
--- @field KEY_I integer
--- @field KEY_J integer
--- @field KEY_K integer
--- @field KEY_L integer
--- @field KEY_M integer
--- @field KEY_N integer
--- @field KEY_O integer
--- @field KEY_P integer
--- @field KEY_Q integer
--- @field KEY_R integer
--- @field KEY_S integer
--- @field KEY_T integer
--- @field KEY_U integer
--- @field KEY_V integer
--- @field KEY_W integer
--- @field KEY_X integer
--- @field KEY_Y integer
--- @field KEY_Z integer
--- @field KEY_UP integer
--- @field KEY_DOWN integer
--- @field KEY_RIGHT integer
--- @field KEY_LEFT integer
local keycode = {}
keycode.__index = keycode


--- @class Timer Minuteur basant son fonctionnement sur l'heure système courante.
local Timer = {}
Timer.__index = Timer

--- Construit un nouveau minuteur commençant directement sur l'heure à l'appel et attendant le nombre de millisecondes
--- en paramètres.
--- Si le paramètre est négatif, la fonction lève une erreur.
---
--- @param millisecondsToWait integer Temps à attendre pour le minuteur sous forme de millisecondes, millisecondsToWait >= 0.
--- @return Timer Instance vers le nouveau minuteur.
function Timer.new(millisecondsToWait) end

--- Renvoie le temps d'attente associé à l'instance courante sous forme de millisecondes.
--- @return integer Temps d'attente associé à l'instance.
function Timer:getMillisecondsToWait() end

--- Modifie le temps d'attente associé à l'instance courante, si le nouveau temps d'attente est
--- négatif, la méthode lève une erreur.
--- @param millisecondsToWait integer nouveau temps d'attente à associer à l'instance, millisecondsToWait >= 0.
function Timer:setMillisecondsToWait(millisecondsToWait) end

--- Renvoie le temps écoulé depuis le lancement du minuteur courant.
--- @return integer temps écoulé depuis le lancement du minuteur sous forme de millisecondes.
function Timer:getElapsedMilliseconds() end

--- Vérifie si le minuteur courant à finis d'attendre.
--- @return boolean true le minuteur a finis d'attendre, false sinon.
function Timer:finished() end

--- Relance le minuteur, se base sur l'heure courante du système.
function Timer:restart() end

--- Fige l'exécution courante tant que le minuteur n'a pas atteint le temps qu'il était censé attendre.
function Timer:wait() end


--- @class Chronometer Chronomètre basé sur l'heure courante au système.
local Chronometer = {}
Chronometer.__index = Chronometer

--- Construit un nouveau chronomètre sur l'heure système.
--- @return Chronometer Instance vers le nouveau chronomètre.
function Chronometer.new() end

--- Renvoie le temps écoulé depuis le lancement du chronomètre courant sous forme de millisecondes.
--- @return integer temps écoulé depuis le lancement du chronomètre.
function Chronometer:getElapsedMilliseconds() end

--- Relance le chronomètre courant, base son heure d'activation sur l'heure système courante.
function Chronometer:restart() end


--- @class time Interface sur la gestion du temps dans topi.
--- @field Timer Timer Minuteur de topi, se base sur le temps système.
--- @field Chronometer Chronometer Chronomètre de topi, se base sur le temps système.
local time = {}
time.__index = time

--- Renvoie l'heure courante sur le système sous forme de millisecondes.
--- @return integer heure courante sur le système sous forme de millisecondes.
function time.nowAsMilliseconds() end


--- @class toolkit Interface vers les fonctions préfabriquées par topi.
--- @field time time Interface vers les fonctions de manipulation du temps (chronomètres, minuteurs ...).
local toolkit = {}
toolkit.__index = toolkit

--- Génère un nombre entre 0 et 1 inclus et le renvoie.
--- @return number nombre aléatoire entre 0 et 1 inclus.
function toolkit.random() end

--- Génère un nombre entre ceux en paramètre et le renvoie.
--- Si a > b alors la fonction lève une erreur.
--- Le nombre aléatoire x doit vérifier a <= x <= b.
---
--- @param a number borne inférieur de l'intervalle dans lequel le nombre aléatoire est généré.
--- @param b number borne supérieur de l'intervalle dans lequel le nombre aléatoire est généré.
---
--- @return number nombre aléatoire généré entre a et b.
function toolkit.numberRandrange(a, b) end

--- Génère un entier aléatoire entre les bornes en paramètre et le renvoie.
--- si a > b alors la fonction lève une erreur.
--- L'entier aléatoire x doit vérifier a <= x <= b.
---
--- @param a integer borne inférieur de l'intervalle dans lequel le nombre aléatoire est généré.
--- @param b integer borne supérieur de l'intervalle dans lequel le nombre aléatoire est généré.
---
--- @return integer nombre aléatoire généré entre a et b.
function toolkit.integerRandrange(a, b) end

--- Calcul la distance entre les deux points en paramètres, tout les deux représentés par leurs coordonnées.
---
--- @param x1 number coordonnée en x du premier point.
--- @param x2 number coordonnée en x du second point.
--- @param y1 number coordonnée en y du premier point.
--- @param y2 number coordonnée en y du second point.
---
--- @return number
function toolkit.dist2d(x1, x2, y1, y2) end


--- @class Topi Interface d'accès des modules de topi.
--- @field App App Interface vers la manipulation d'applications graphique sur topi.
--- @field types types Interface vers la manipulation des types préfabriqués pour l'utilisateur dans topi.
--- @field keycode keycode Interface vers les touches (de clavier ou manette) gérées par topi.
--- @field toolkit toolkit Interface vers les fonctions préfabriquées par topi.
local Topi = {}
Topi.__index = Topi

return Topi
