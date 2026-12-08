_root.Localizer.Localize("_root.Text_CreatedBy","CreatedBy");
_root.Localizer.Localize("_root.Text_NowLoading","NowLoading");
haveLocalizedFrame50 = false;
var down = getBytesLoaded() / (getBytesTotal() - 48000);
if(down < 0)
{
   down = 0;
}
if(down > 1)
{
   down = 1;
}
var waitTime = !ONLINE ? 0 : 2000;
if(_framesloaded >= 79 && getTimer() - InitCount > waitTime && localizationFinished)
{
   meter._xscale = 100;
   gotoAndStop("init");
}
else
{
   meter._xscale = down * 100;
   play();
}
