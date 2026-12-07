on(release){
   _parent.v.QuitWasPressed = false;
   _parent.v.pause = false;
   _parent.barre.action = "retourPause";
   _parent.barre.gotoAndPlay("retourPause");
   _parent.controler.hideFallObj(true);
   this.gotoAndStop(1);
}
