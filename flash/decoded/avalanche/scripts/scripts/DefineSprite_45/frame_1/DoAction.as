_root.stop();
PercentLoaded = _root.getBytesLoaded() / _root.getBytesTotal() * 100;
if(PercentLoaded != 100)
{
   tghbar._xscale = PercentLoaded;
}
else
{
   gotoAndStop("loaded");
   play();
}
