on(press){
   _root.scoreBoard.btnSubmit._visible = false;
   _root.scoreBoard.btnCancel._visible = false;
   _root.game.PlayButtonSound();
   _root.game.SendScore(this._parent.playerName.text);
}
