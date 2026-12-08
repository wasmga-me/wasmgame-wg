onClipEvent(enterFrame){
   if(0 >= this._alpha)
   {
      goalpha *= -1;
   }
   if(this._alpha >= 100)
   {
      goalpha *= -1;
   }
   this._alpha -= goalpha;
}
