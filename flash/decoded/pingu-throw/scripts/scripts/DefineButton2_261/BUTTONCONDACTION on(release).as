on(release){
   _parent.tsch._visible = false;
   i = 1;
   while(i <= _parent.spurtemp)
   {
      _parent["spur" + i].removeMovieClip();
      i++;
   }
   _parent.spurtemp = 0;
   _parent._x = 0;
   this._y = -10;
   this.aktiv = false;
   _parent.ball._y = _parent.ball.starty;
   _parent.ball.xspeed = 0;
   _parent.ball.gotoAndPlay(1);
   _parent.ball._x = _parent.ball.startx;
   _parent.ball.yspeed = random(50) / 40;
   _parent.ball.act = "fall";
}
