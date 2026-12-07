on(press){
   if(_root.game.gameState == -1)
   {
      return undefined;
   }
   if(_root.game.gameState < 2)
   {
      _root.game.AddTower(3,true);
   }
}
