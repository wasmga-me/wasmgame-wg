if(_parent._xscale > 10 && getTimer() - count < 1000)
{
   _parent._xscale *= 0.65;
   _parent._yscale = _parent._xscale;
   prevFrame();
}
else
{
   stop();
   _parent.removeMovieClip();
}
