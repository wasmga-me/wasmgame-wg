on(press){
   if(_root.startPanel.fade > 0)
   {
      return undefined;
   }
   with(_root.game)
   {
      difficulty = 4;
      NoPellet = true;
      NoDart = true;
      NoSwarm = true;
      Init();
      _root.startPanel.Fade();
      PlayButtonSound();
   }
}
