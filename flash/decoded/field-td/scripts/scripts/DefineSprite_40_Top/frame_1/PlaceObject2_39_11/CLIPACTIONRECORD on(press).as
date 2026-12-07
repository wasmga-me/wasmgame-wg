on(press){
   if(_root.game.gameState > 2)
   {
      return undefined;
   }
   if(_root.game.gameState == -1)
   {
      return undefined;
   }
   if(msg.text == "START")
   {
      _root.game.Start();
   }
   else if(msg.text == "PAUSE")
   {
      _root.game.Pause();
   }
   else if(msg.text == "RESUME")
   {
      _root.game.Resume();
   }
   _root.game.PlayButtonSound();
}
