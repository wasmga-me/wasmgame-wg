onClipEvent(load){
   this._yscale = !random(2) ? 100 : -100;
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
