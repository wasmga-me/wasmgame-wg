function ButtonClicked(v)
{
   if(v == 1)
   {
      help = true;
   }
   view(true);
}
function view(trigger)
{
   var _loc1_ = this;
   var _loc2_ = _parent;
   if(!trigger)
   {
      if(Math.abs(_loc1_._y - dest) > 18)
      {
         _loc1_._y -= (_loc1_._y - dest) / 3;
         return true;
      }
      _loc1_._y = dest;
      if(dest == shut)
      {
         _loc1_._visible = false;
         if(help)
         {
            help = false;
            _loc2_.pause = false;
            _loc2_.doPause(_loc2_.assist);
         }
         else
         {
            _loc2_.doPause();
         }
      }
      else
      {
         _loc2_.tell--;
      }
      return false;
   }
   if(_loc1_._y > open)
   {
      dest = open;
      _loc1_._visible = true;
   }
   else
   {
      dest = shut;
   }
   active = true;
   _loc1_.play();
}
stop();
if(!dist)
{
   help = false;
   open = this._y;
   dist = 312 - open;
   shut = open + dist;
   dest = open;
   this._y = shut;
   this._visible = false;
}
