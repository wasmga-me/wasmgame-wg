if(getTimer() - this.count > 1000)
{
   stop();
   _parent.removeMovieClip();
}
if(this.growing)
{
   _parent._xscale *= 1.2;
   _parent._yscale = _parent._xscale;
   if(_parent._xscale > 150)
   {
      growing = false;
   }
   prevFrame();
   return undefined;
}
if(_parent._xscale > 50)
{
   _parent._xscale *= 0.75;
   _parent._yscale = _parent._xscale;
   prevFrame();
}
else
{
   stop();
   _parent.removeMovieClip();
}
