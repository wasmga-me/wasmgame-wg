on(press){
   var §\x01§ = 49;
   var §\x0f§ = 1;
   _parent._parent.popgame.playerScore -= _parent._parent.popgame.levelScore;
   _parent._parent.popgame.levelScore = 0;
   _parent.dest = "play";
   _parent.gotoAndPlay("drawOff");
}
