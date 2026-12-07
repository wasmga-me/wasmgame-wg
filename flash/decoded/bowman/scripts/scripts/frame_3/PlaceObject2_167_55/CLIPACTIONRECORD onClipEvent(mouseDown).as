onClipEvent(mouseDown){
   if(_root.turn == 2 && _root.hitoHP > 0 && _root.hito2HP > 0)
   {
      drag = true;
      this.yumi.gotoAndStop(2);
      xzero = _xmouse;
      yzero = _ymouse;
      _root.gravity = 0.5;
      _root.sign._visible = true;
      _root.sign._x = _root._xmouse;
      _root.sign._y = _root._ymouse;
      nagasa = 3;
      radian = 0;
      muki = true;
      kakudo = 0;
      power = 0;
   }
}
