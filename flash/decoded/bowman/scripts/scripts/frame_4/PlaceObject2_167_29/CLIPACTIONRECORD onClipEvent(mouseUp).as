onClipEvent(mouseUp){
   if(drag)
   {
      _root.turn = 2;
      drag = false;
      _root.sign._visible = false;
      this.yumi.gotoAndStop(this.yumi._totalframes);
      addx = Math.cos(radian) * power * 1.5;
      addy = Math.sin(radian) * power * 1.5;
      _root.depth++;
      _root.yaba.attachMovie("ya","ya" + _root.depth,_root.depth);
      _root.yaba["ya" + _root.depth]._x = this._x + Math.cos(radian) * 32;
      _root.yaba["ya" + _root.depth]._y = this._y + Math.sin(radian) * 32;
      _root.yaba["ya" + _root.depth].addx = addx;
      _root.yaba["ya" + _root.depth].addy = addy;
      _root.yaba["ya" + _root.depth].mydepth = _root.depth;
      _root.hito2.wait = 50;
   }
}
