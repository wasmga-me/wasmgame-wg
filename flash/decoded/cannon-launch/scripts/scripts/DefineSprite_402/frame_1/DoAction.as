_alpha = 0;
_Y = 0;
this.onEnterFrame = function()
{
   _X = _root.kitty._x;
   height = Math.round(- _root.pos);
   height_text = Math.round(height / 30) + " ft";
   if(height > 10)
   {
      if(_alpha < 100)
      {
         _alpha = _alpha + 10;
      }
   }
   else if(_alpha > 0)
   {
      _alpha = _alpha - 10;
   }
};
