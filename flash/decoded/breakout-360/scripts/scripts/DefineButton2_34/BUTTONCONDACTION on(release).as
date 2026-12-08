on(release){
   Mouse.hide();
   _root.showmouse = true;
   _root.beginlevel = true;
   this._visible = false;
   _root.balle.ballmovie.gotoAndPlay(2);
   _root.myScore += _root.combibonus;
   _root.combibonus = 0;
   _root.brickcounter = 0;
   _root.hithighlite._visible = false;
}
