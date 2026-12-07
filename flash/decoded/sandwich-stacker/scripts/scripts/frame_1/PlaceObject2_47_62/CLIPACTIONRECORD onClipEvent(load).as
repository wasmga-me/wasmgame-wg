onClipEvent(load){
   Btotal = _parent.getBytesTotal();
   var Bloaded = _parent.getBytesLoaded();
   if(_parent._framesloaded >= 70)
   {
      _parent.gotoAndStop("Play");
   }
}
