local topi = require("topi")

local App = {}
App.__index = App

function App.new()
  local self = setmetatable({}, App)
  return self
end

--- Interface de mise à jour de la logique de jeu.
--- @param dt number delta time capé au framerate de la fenêtre courante.
--- @param ctxt AppContext contexte d'exécution de la fenêtre courante.
function App:update(dt, ctxt)
  print(dt)

  if ctxt.input:isRightMouseButtonHeld() then
    ctxt:setFramerateLimit(10)
  end

  if ctxt.input:isRightMouseButtonReleased() then
    ctxt:setFramerateLimit(120)
  end

  if ctxt.input:isKeyPressed(topi.keycode.KEY_SPACE) then
    ctxt:sendKillSignal()
  end

  if ctxt.input:isKeyHeld(topi.keycode.KEY_RIGHT) then
    print("qmlkjdf")
  end

  if ctxt.input:isKeyHeld(topi.keycode.KEY_LEFT) then
    print("sutopatikuna")
  end

  print(topi.toolkit.integerRandrange(2, 78))
end

--- Interface d'affichage appelées par topi.
--- @param renderer RenderContext
function App:display(renderer)
  renderer:setDrawColor(topi.types.Color.new(255, 0, 0))
  renderer:setStrokeWeight(0)
  renderer:drawRect(0, 0, 120, 70)

  renderer:setDrawColor(topi.types.Color.new(0, 0, 255))
  renderer:setStrokeColor(topi.types.Color.new(0, 255, 0))
  renderer:setStrokeWeight(10)
  renderer:drawCircle(78, 100, 30.8)

  renderer:setDrawColor(topi.types.Color.new(200, 200, 200))
  renderer:drawLine(80, 6, 200, 70, 20)

  renderer:setDrawColor(topi.types.Color.WHITE)
  renderer:setFont("./JetBrainsMonoNerdFont-Bold.ttf", 30)
  renderer:drawText("Hello world!", 10, 200)

  renderer:setImageScale(1)
  renderer:drawImage("./tileset.png", 300, 5)

  renderer:setImageScale(3.0)
  renderer:drawImage("./tileset.png", 300, 50)

  renderer:drawImagePart(
    "./tileset.png",
    300, 150,
    topi.types.Rect.new(64, 0, 32, 32)
  )

  renderer:setDrawColor(topi.types.Color.GREEN)
  renderer:setStrokeWeight(20)
  renderer:setStrokeColor(topi.types.Color.BLUE)
  renderer:drawTriangle(220, 300, 170, 390, 400, 400)
end

local app = App.new()
topi.App.new(
  "test",
  600, 600,
  app
):run()
