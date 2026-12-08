totalBytes = Math.round(getBytesTotal() / 1024);
loadedBytes = Math.round(getBytesLoaded() / 1024);
percentDone = Math.round(loadedBytes / totalBytes * 100);
if(_root._framesloaded >= _root._totalframes)
{
   gotoAndStop("game");
}
