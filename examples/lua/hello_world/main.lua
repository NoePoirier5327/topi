--- Se fichier contient l'ensemble du code présent dans la documentation du projet pour lua.

local topi = require("topi")
local color = topi.types.Color

--- Dimensions 
local WINDOW_WIDTH = 600
local WINDOW_HEIGHT = 600

local app = { btnPressed = false }
app.__index = app

--- Méthode de mise à jour de la logique de l'application courante.
--- @param dt number delta time associé à la fenêtre courante en secondes.
--- @param ctxt AppContext contexte d'exécution de la fenêtre courante, point d'accès vers les entrées.
function app:update(dt, ctxt)
  if ctxt.input:isAnyMouseButtonHeld() then
    self.btnPressed = true
  elseif ctxt.input:isAnyMouseButtonReleased() then
    self.btnPressed = false
  end
end

--- Méthode de mise à jour de l'affichage de l'application courante.
--- @param renderer RenderContext interface sur le contexte d'affichage de la fenêtre courante.
function app:display(renderer)
  -- On défini la couleur de la fenêtre en fonction du bouton appuyé
  -- sur la souris.
  if self.btnPressed then
    renderer:setDrawColor(color.GREEN)
  else
    renderer:setDrawColor(color.RED)
  end

  -- On affiche un rectangle faisant la taille de fenêtre.
  renderer:drawRect(0, 0, WINDOW_WIDTH, WINDOW_HEIGHT)
end

-- On appel une nouvelle fenêtre sur l'instance de l'application décrite plus haut et on la lance.
topi.App.new(
  "Example - Hello World!",     -- Titre de la nouvelle fenêtre.
  WINDOW_WIDTH, WINDOW_HEIGHT,  -- Dimensions de la nouvelle fenêtre.
  app                           -- Instance de l'application à associer à la nouvelle fenêtre.
):run() -- On la lance.
