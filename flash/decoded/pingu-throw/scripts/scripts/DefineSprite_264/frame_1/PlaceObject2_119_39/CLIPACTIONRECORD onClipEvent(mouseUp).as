onClipEvent(mouseUp){
   if(_parent.ball._currentframe == 1)
   {
      _parent.ball.play();
      _parent.ball.aktiv = true;
      this.gotoAndPlay(2);
   }
   else if(_parent.ball.act == "fall")
   {
      play();
   }
}
