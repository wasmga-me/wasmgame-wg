onClipEvent(load){
   this.onEnterFrame = function()
   {
      if(_parent._parent._parent.v.pause)
      {
         stop();
      }
      else
      {
         play();
      }
   };
}
