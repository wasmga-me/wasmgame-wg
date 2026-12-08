onClipEvent(enterFrame){
   if(this.hitTest(_parent._parent.MAN.feet))
   {
      trapReveal = true;
   }
   if(trapReveal == true)
   {
      _alpha = _alpha - 20;
   }
}
