function ButtonClicked(v)
{
   if(v == 1)
   {
      _parent.okay = true;
   }
   view(true);
}
function view(trigger)
{
   var _loc1_ = this;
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
         _parent.doPause();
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
   open = this._y;
   dist = 312 - open;
   shut = open + dist;
   dest = open;
   this._y = shut;
   this._visible = false;
}
