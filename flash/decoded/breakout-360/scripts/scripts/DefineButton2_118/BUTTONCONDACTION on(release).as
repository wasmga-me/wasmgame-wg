on(release){
   if(_parent._currentframe != 3)
   {
      _root.gotohighscore = true;
   }
   _root.gotoAndStop("highscore");
   _root.startscreen._visible = false;
}
