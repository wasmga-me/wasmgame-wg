onClipEvent(load){
   function Show()
   {
      t = 24;
      _visible = true;
      qualityLevel.text = _quality.charAt(0) + _quality.substr(1,_quality.length - 1).toLowerCase();
   }
   _visible = false;
   t = 0;
}
