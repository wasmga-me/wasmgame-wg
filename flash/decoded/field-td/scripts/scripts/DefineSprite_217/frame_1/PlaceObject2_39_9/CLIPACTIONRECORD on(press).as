on(press){
   if(_root.startPanel.fade > 0)
   {
      return undefined;
   }
   with(_root.game)
   {
      difficulty = 5;
      onlySpawn = true;
      Init();
      _root.startPanel.Fade();
      PlayButtonSound();
   }
}
