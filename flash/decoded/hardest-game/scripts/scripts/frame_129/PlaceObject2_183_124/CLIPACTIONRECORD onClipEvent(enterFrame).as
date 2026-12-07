onClipEvent(enterFrame){
   if(hitTest(_root.player) && _alpha == 100 && _root.player._alpha == 100)
   {
      _root.currentCoins++;
      _alpha = 0;
      _root.player.play();
   }
   if(_root.player._alpha < 2 && _alpha == 0)
   {
      _root.currentCoins--;
      _alpha = 100;
   }
}
