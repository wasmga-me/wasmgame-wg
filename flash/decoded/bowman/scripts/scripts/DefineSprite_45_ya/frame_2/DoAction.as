frag = 30;
if(com)
{
   _root.hitresult = this._x - _root.hito._x;
}
if(_root.wind != 0)
{
   _root.wind += Math.random() * 0.2 - 0.1;
   if(Math.abs(_root.wind) > 0.5)
   {
      _root.wind = _root.wind / Math.abs(_root.wind) * 0.5;
   }
}
this.onEnterFrame = function()
{
   syori();
   if(Key.isDown(39) && _root.camera != mydepth)
   {
      this.removeMovieClip();
   }
};
