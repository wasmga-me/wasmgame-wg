on(press){
   if(_root.startPanel.fade > 0)
   {
      return undefined;
   }
   _root.game.difficulty = 1;
   _root.game.Init();
   _root.startPanel.Fade();
   _root.game.PlayButtonSound();
}
