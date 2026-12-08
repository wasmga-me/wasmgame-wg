function ButtonClicked(v)
{
   if(v == 1)
   {
      upload = true;
   }
   _parent.DoGameBreak(true);
   view(true);
}
function view(trigger)
{
   var _loc1_ = _parent;
   var _loc2_ = this;
   if(!trigger)
   {
      if(Math.abs(_loc2_._y - dest) > 18)
      {
         _loc2_._y -= (_loc2_._y - dest) / 3;
         return true;
      }
      _loc2_._y = dest;
      if(dest == shut)
      {
         _loc2_._visible = false;
         _loc1_.okay = true;
         _loc1_.doPause();
      }
      return false;
   }
   var _loc3_;
   if(upload)
   {
      _root.Localizer.LocalizeButton("_root.endgame.UploadButton","EndGameUploaded");
      UploadButton.SetEnabled(false);
      upload = false;
      _loc1_.doReport(false);
   }
   else if(_loc2_._y > open)
   {
      if(OldUploadX == 0)
      {
         OldUploadX = UploadButton._x;
         OldPlayX = PlayButton._x;
      }
      else
      {
         UploadButton._x = OldUploadX;
         PlayButton._x = OldPlayX;
      }
      if(_loc1_.REPORT == -1)
      {
         UploadButton._visible = false;
      }
      else if(_loc1_.REPORT == 0)
      {
         UploadButton._visible = false;
      }
      else
      {
         _root.Localizer.LocalizeButton("_root.endgame.UploadButton","EndGameUpload");
         UploadButton._visible = true;
         UploadButton.SetEnabled(true);
      }
      if(!_loc1_.UseInternalGameOverDialog)
      {
         PlayButton._visible = false;
      }
      if(UploadButton._visible && !PlayButton._visible)
      {
         UploadButton._x = (UploadButton._x + PlayButton._x) / 2;
      }
      else if(!UploadButton._visible && PlayButton._visible)
      {
         PlayButton._x = (UploadButton._x + PlayButton._x) / 2;
      }
      dest = open;
      _loc3_ = !_loc1_.mGameDuration ? Math.floor((getTimer() - _loc1_.startTime) / 1000) : _loc1_.mGameDuration;
      var secs = _loc3_ % 60;
      var mins = Math.floor(_loc3_ / 60);
      time = mins + (secs >= 10 ? ":" : ":0") + secs;
      mass = _loc1_.mass;
      rate = Math.floor(_loc1_.mass / (_loc3_ / 60) * 10) / 10;
      best = _loc1_.best;
      _loc2_._visible = true;
   }
   else
   {
      dest = shut;
   }
   active = true;
   _loc2_.gotoAndPlay(2);
}
stop();
if(!dist)
{
   open = this._y;
   dist = 312 - open;
   shut = open + dist;
   dest = open;
   upload = false;
   OldUploadX = 0;
   OldPlayX = 0;
   this._y = shut;
   this._visible = false;
}
