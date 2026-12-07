onClipEvent(enterFrame){
   if(_global.gpause != true)
   {
      _parent._y += _parent.dspeed;
      if(this.hitTest(_root.char._x,_root.char._y - _root.char._height / 2 - 2,true) and deadly == true and _root.char.airborne == false)
      {
         _root.char.dx = _root.char._x;
         _root.char.dy = _root.char._y;
         _root.char.dead = true;
      }
      if(_root.gd.hitTest(_parent._x + _parent._parent._x,_parent._y + _parent._height / 2 + chi + _parent._parent._y,true) and end != true or _root.gd.hitTest(_parent._x - _parent._width / 2 + _parent._parent._x,_parent._y + chi + _parent._height / 2 + _parent._parent._y,true) and end != true or _root.gd.hitTest(_parent._x + _parent._width / 2 + _parent._parent._x,_parent._y + chi + _parent._height / 2 + _parent._parent._y,true) and end != true)
      {
         deadly = true;
      }
      nums = _parent.nums;
      i = 1;
      while(i < 10)
      {
         agda = i + nums;
         while(_root.falling["bl" + agda].hitTest(this))
         {
            _root.falling["bl" + agda]._y--;
         }
         i++;
      }
      if(this.hitTest(_root.char._x,_root.char._y + _root.char._height / 2 + 2,true) and _root.char.nodblj == true)
      {
         _root.char.vmov = _parent.dspeed + 1;
      }
      if(this.hitTest(_root.char._x - _root.char._width / 2 - 2,_root.char._y,true) and _root.char.wallj == true or this.hitTest(_root.char._x + _root.char._width / 2 + 2,_root.char._y,true) and _root.char.wallj == true)
      {
         if(_root.char.vmovb < _parent.dspeed)
         {
            _root.char.vmovb += 1;
         }
      }
      if(_root.gd.hitTest(_parent._x + _parent._parent._x,_parent._y + _parent._height / 2 + _parent._parent._y,true) and end != true or _root.gd.hitTest(_parent._x - _parent._width / 2 + _parent._parent._x,_parent._y + _parent._height / 2 + _parent._parent._y,true) and end != true or _root.gd.hitTest(_parent._x + _parent._width / 2 + _parent._parent._x,_parent._y + _parent._height / 2 + _parent._parent._y,true) and end != true)
      {
         if(_root.char.dscreen != true)
         {
            _parent.dspeed = 0;
            while(_root.gd.hitTest(_parent._x + _parent._parent._x,_parent._y + _parent._height / 2 + _parent._parent._y - 1,true))
            {
               _parent._y--;
            }
            while(_root.gd.hitTest(_parent._x + _parent._width / 2 + _parent._parent._x,_parent._y + _parent._height / 2 + _parent._parent._y - 1,true))
            {
               _parent._y--;
            }
            while(_root.gd.hitTest(_parent._x - _parent._width / 2 + _parent._parent._x,_parent._y + _parent._height / 2 + _parent._parent._y - 1,true))
            {
               _parent._y--;
            }
            _root.gd.attachMovie("bbcode","bc" + _global.dubs,_global.dubs);
            _root.gd["bc" + _global.dubs]._x = _parent._x + _parent._parent._x - _root.gd._x;
            _root.gd["bc" + _global.dubs]._y = _parent._y + _parent._parent._y - _root.gd._y;
            _root.gd["bc" + _global.dubs].colour = colour;
            _global.dubs++;
            end = true;
            _parent.removeMovieClip();
         }
      }
   }
}
