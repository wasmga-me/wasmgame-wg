if(getTimer() - count < 1000 && this._alpha > 20)
{
   this._y -= 1;
   this._alpha *= 0.9;
}
else
{
   this.removeMovieClip();
}
