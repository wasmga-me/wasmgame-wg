on(press){
   _root.scoreBoard._visible = false;
   _root.game.PlayButtonSound();
   if(!_root.game.Chk())
   {
      getURL("http://www.handdrawngames.com/DesktopTD", "_self");
   }
}
