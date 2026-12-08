zimen = Math.random() * 20;
this._visible = false;
this.onEnterFrame = function()
{
   var _loc1_ = this;
   var _loc2_ = _root;
   okure--;
   if(okure < 0)
   {
      _loc1_._visible = true;
      if(_loc1_._y < zimen + 270)
      {
         addy += _loc2_.gravity;
         addx += _loc2_.wind;
         _loc1_._x += addx;
         _loc1_._y += addy;
      }
      else
      {
         teisu = _loc1_._xscale / 20;
         _loc2_.tinuri.beginFill(16711680,100);
         _loc2_.tinuri.lineStyle(undefined);
         _loc2_.tinuri.moveTo(_loc1_._x,_loc1_._y - teisu / 2);
         _loc2_.tinuri.curveTo(_loc1_._x + teisu,_loc1_._y - teisu / 2,_loc1_._x + teisu,_loc1_._y);
         _loc2_.tinuri.curveTo(_loc1_._x + teisu,_loc1_._y + teisu / 2,_loc1_._x,_loc1_._y + teisu / 2);
         _loc2_.tinuri.curveTo(_loc1_._x - teisu,_loc1_._y + teisu / 2,_loc1_._x - teisu,_loc1_._y);
         _loc2_.tinuri.curveTo(_loc1_._x - teisu,_loc1_._y - teisu / 2,_loc1_._x,_loc1_._y - teisu / 2);
         _loc2_.tinuri.endFill();
         _loc1_.removeMovieClip();
      }
   }
};
