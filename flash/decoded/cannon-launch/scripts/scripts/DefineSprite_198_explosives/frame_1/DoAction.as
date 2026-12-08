stop();
this.onEnterFrame = function()
{
   _X = _X - _root.speed;
   if(this.hitTest(_root.kitty._x,_root.kitty._y,true) && !_root.kitty.dead && Math.floor(_root.speed) != 0 && !dead && _root.kitty.ysp > 0)
   {
      _root.kitty.ysp = -28 - Math.abs(_root.kitty.ysp);
      _root.kitty.xsp = 2 + _root.speed * 1.2;
      dead = true;
      play();
   }
   if(_X < -780)
   {
      removeMovieClip(this);
   }
};
