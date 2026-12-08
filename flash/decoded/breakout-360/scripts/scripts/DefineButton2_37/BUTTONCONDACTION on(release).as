on(release){
   Mouse.hide();
   _root.showmouse = true;
   _root.beginlevel = true;
   this._visible = false;
   _root.balle.maketargetList(_root["brickNum" add (_root._currentframe - 1)],_root["obstakelNum" add (_root._currentframe - 1)]);
   _root.balle.ballmovie.gotoAndPlay(2);
   _root.timebonus.bonus = _root.initT = getTimer() + 300000;
   _root.timebonus.bonus = Math.floor((_root.initT - getTimer()) / 1000);
   _root.gotimer = true;
   _root.bonushighlite._visible = false;
   _root.myScore += _root.combibonus;
   _root.combibonus = 0;
   _root.brickcounter = 0;
   _root.hithighlite._visible = false;
}
