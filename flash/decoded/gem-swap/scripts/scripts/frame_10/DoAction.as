function GetBoolParam(theVar, theDef)
{
   var _loc1_ = theVar;
   var _loc2_ = theDef;
   if(_loc2_ == null)
   {
      _loc2_ = false;
   }
   if(_loc1_ == null)
   {
      return _loc2_;
   }
   _loc1_ = _loc1_.toLowerCase();
   if(_loc1_ == "yes" || _loc1_ == "true" || _loc1_ == "on" || _loc1_ == "1")
   {
      return true;
   }
   if(_loc1_ == "no" || _loc1_ == "false" || _loc1_ == "off" || _loc1_ == "0")
   {
      return false;
   }
   return _loc2_;
}
gotoAndStop("load");
InitCount = getTimer();
ShowHelp = GetBoolParam(ShowHelp,true);
ShowMute = GetBoolParam(ShowMute,true);
ShowUpsell = GetBoolParam(ShowUpsell,true);
UseInternalGameOverDialog = GetBoolParam(UseInternalGameOverDialog,true);
ShowAd = GetBoolParam(ShowAd,false);
LogUser = GetBoolParam(LogUser,false);
hack = GetBoolParam(hack,false);
HaveCalledGameReady = false;
if(ScoreUpload == null || ScoreUpload.toLowerCase() == "silent")
{
   REPORT = -1;
}
else
{
   REPORT = !GetBoolParam(ScoreUpload,false) ? 0 : 1;
}
if(ScoreBroadcast != null)
{
   ScoreBroadcast = Number(ScoreBroadcast);
}
else
{
   ScoreBroadcast = 0;
}
if(!ONLINE)
{
   LOGUSER = false;
}
