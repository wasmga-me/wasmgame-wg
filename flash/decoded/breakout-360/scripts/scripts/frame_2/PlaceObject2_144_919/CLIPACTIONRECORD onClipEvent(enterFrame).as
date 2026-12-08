onClipEvent(enterFrame){
   if(_visible)
   {
      if(this._alpha >= 100)
      {
         loopalpha *= -1;
      }
      if(0 >= this._alpha)
      {
         loopalpha *= -1;
      }
      this._alpha -= loopalpha;
   }
}
