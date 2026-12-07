on(press){
   this._parent._parent.field.startBalls();
   this._parent._parent.field.setPause(false);
   this._parent._parent.field.setIsClearing(false);
   this._parent.removeMovieClip();
}
