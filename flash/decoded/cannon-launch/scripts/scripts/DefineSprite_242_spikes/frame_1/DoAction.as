stop();
this.onEnterFrame = function()
{
   _X = _X - _root.speed;
   if(this.hitTest(_root.kitty._x,_root.kitty._y,true) && !_root.kitty.dead && Math.floor(_root.speed) != 0 && !dead && _root.kitty.ysp > 0)
   {
      _root.kitty.setZeroes();
      play();
      dead = true;
   }
   if(dead)
   {
      if(_root.kitty._y < 355)
      {
         _root.kitty._y += 4;
      }
   }
   if(_X < -780)
   {
      removeMovieClip(this);
   }
};
