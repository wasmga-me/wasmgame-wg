onClipEvent(enterFrame){
   if(_root.getBytesTotal() > 0 && _currentframe != 101)
   {
      var percentage = Math.floor(_root.getBytesLoaded() / _root.getBytesTotal() * 100);
      if(percentage >= 100)
      {
         this.gotoAndStop(101);
      }
      else if(percentage > 0)
      {
         this.gotoAndStop(percentage);
      }
   }
}
