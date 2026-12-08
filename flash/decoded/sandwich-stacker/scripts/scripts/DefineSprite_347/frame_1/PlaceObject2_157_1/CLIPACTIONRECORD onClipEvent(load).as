onClipEvent(load){
   this.onEnterFrame = function()
   {
      stop();
      if(_parent._parent._parent._parent.v.pause == false)
      {
         play();
      }
   };
}
