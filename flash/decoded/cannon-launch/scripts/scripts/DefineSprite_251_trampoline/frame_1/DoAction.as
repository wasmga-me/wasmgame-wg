stop();
this.onEnterFrame = function()
{
   _X = _X - _root.speed;
   if(this.hitTest(_root.kitty._x,_root.kitty._y,true) && !_root.kitty.dead && Math.floor(_root.speed) != 0 && _root.kitty.ysp > 0)
   {
      _root.kitty.ysp *= -1.4;
      play();
   }
   if(_X < -780)
   {
      removeMovieClip(this);
   }
};
