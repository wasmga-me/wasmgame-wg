stop();
this.onEnterFrame = function()
{
   _X = _X - _root.speed;
   if(hitarea.hitTest(_root.kitty._x,_root.kitty._y,true) && !_root.kitty.dead && Math.floor(_root.speed) != 0)
   {
      _root.kitty.setZeroes();
      _root.kitty._visible = false;
      play();
   }
   if(_X < -780)
   {
      removeMovieClip(this);
   }
};
