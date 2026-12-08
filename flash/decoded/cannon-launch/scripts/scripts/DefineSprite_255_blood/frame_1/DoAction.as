this.onEnterFrame = function()
{
   _X = _X - _root.speed;
   if(_X < -730)
   {
      removeMovieClip(this);
   }
};
gotoAndStop(random(3) + 2);
