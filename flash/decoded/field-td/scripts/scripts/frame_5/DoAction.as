function onEnterFrame()
{
   game.FrameTick();
   game.CommTick();
}
var game = new Game();
var keyListener = new Object();
keyListener.onKeyDown = function()
{
   if(_root.game.gridField.dragTower != undefined && Key.isDown(27))
   {
      _root.game.CancelSelect();
   }
   if(Key.isDown(16))
   {
      game.shiftDown = true;
   }
   if(Key.isDown(32))
   {
      game.KeyPress(32);
   }
   if(Key.isDown(78))
   {
      game.KeyPress(78);
   }
   if(Key.isDown(85))
   {
      game.KeyPress(85);
   }
   if(Key.isDown(83))
   {
      game.KeyPress(83);
   }
   if(Key.isDown(48))
   {
      game.KeyPress(48);
   }
   if(Key.isDown(49))
   {
      game.KeyPress(49);
   }
   if(Key.isDown(50))
   {
      game.KeyPress(50);
   }
   if(Key.isDown(51))
   {
      game.KeyPress(51);
   }
   if(Key.isDown(52))
   {
      game.KeyPress(52);
   }
   if(Key.isDown(53))
   {
      game.KeyPress(53);
   }
   if(Key.isDown(54))
   {
      game.KeyPress(54);
   }
};
keyListener.onKeyUp = function()
{
   if(!Key.isDown(27))
   {
      game.shiftDown = false;
   }
};
Key.addListener(keyListener);
game.SetMap(28,24,50,68,14,9,14,10,17);
game.ShowStart();
