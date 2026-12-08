on(press){
   _parent.v.pause = false;
   _parent.barre.action = "retourPause";
   _parent.barre.gotoAndPlay("retourPause");
   _parent.v.PauseWasPressed = false;
   _parent.gotoAndStop("game");
   gotoAndStop(1);
}
