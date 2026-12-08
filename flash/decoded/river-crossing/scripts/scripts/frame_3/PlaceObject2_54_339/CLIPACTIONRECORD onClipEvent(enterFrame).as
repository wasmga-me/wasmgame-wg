onClipEvent(enterFrame){
   download = int(_root.getBytesLoaded() / 1000) + " kb";
   ahuz = _root.getBytesLoaded() / _root.getBytesTotal() * 100;
   percent = ahuz + "%";
   this.pass._xscale = ahuz;
   if(percent == "100%")
   {
      _root.gotoAndPlay("ready");
   }
}
