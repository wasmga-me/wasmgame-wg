function ButtonClicked(v)
{
   if(v != 0)
   {
      _parent.timep = v == 2;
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
      else
      {
         gotoAndStop("demo");
      }
      return false;
   }
   if(_loc1_._y > open)
   {
      if(_loc1_.ShowOptions)
      {
         _root.Localizer.LocalizeDropShadow("_root.assist.Text_Title","AssistIntroTitle");
         PlayButton._visible = false;
         PlaySimpleButton._visible = true;
         PlayTimedButton._visible = true;
         _loc1_.ShowOptions = false;
      }
      else
      {
         _root.Localizer.LocalizeDropShadow("_root.assist.Text_Title","AssistTitle");
         PlayButton._visible = true;
         PlaySimpleButton._visible = false;
         PlayTimedButton._visible = false;
      }
      dest = open;
      _loc1_._visible = true;
   }
   else
   {
      dest = shut;
      _parent.grid._visible = true;
   }
   active = true;
   _loc1_.gotoAndPlay(2);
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
