onClipEvent(enterFrame){
   topScore.text = _root.TopScore;
   if(_visible)
   {
      _alpha = _alpha + (100 - _alpha) / 2;
   }
}
