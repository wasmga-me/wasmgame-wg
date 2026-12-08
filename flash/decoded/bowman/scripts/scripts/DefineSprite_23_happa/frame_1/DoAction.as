this.gotoAndStop(Math.ceil(Math.random() * _totalframes));
kieru = 0;
this._alpha = 0;
randro = Math.random() * 40 + 80;
this.onEnterFrame = function()
{
   var _loc1_ = this;
   _loc1_._x += _root.wind * 20;
   _loc1_._rotation += _root.wind * randro;
   _loc1_._alpha = 8 * (50 - Math.abs(kieru - 50));
   kieru++;
   if(kieru > 100)
   {
      _loc1_.removeMovieClip();
   }
};
