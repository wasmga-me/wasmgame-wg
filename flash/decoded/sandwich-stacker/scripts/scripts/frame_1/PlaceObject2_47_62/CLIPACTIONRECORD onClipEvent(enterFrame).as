onClipEvent(enterFrame){
   var Bloaded = _parent.getBytesLoaded();
   if(_parent._framesloaded >= 70)
   {
      _parent.gotoAndStop("Play");
   }
   var pourcent = Math.floor(Bloaded / Btotal * 100);
   bar._xscale = pourcent;
}
