on(press){
   if(_root.game.gameState == -1)
   {
      return undefined;
   }
   _root.game.ShowStart();
   _root.game.PlayButtonSound();
}
