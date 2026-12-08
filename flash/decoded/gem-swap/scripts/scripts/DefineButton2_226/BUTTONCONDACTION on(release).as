on(release){
   _parent.okay = true;
   _parent.pause = true;
   _parent.doPause();
   gotoAndStop(1);
   _parent.gotoAndStop("game");
}
