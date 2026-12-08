onClipEvent(enterFrame){
   this._rotation += 5;
   if(0 >= this._alpha)
   {
      _parent.gotoAndStop(1);
   }
   else
   {
      this._alpha -= 5;
   }
}
