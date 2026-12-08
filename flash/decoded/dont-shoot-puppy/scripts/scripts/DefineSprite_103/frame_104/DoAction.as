function markone()
{
   if(_root.DreamPuppy._x < 70)
   {
      _root.DreamPuppy.stop();
      _root.DreamPuppy2.gotoAndPlay("startwalk");
      _global.dream = 1;
      clearInterval(_global.markonetime);
   }
}
stop();
_root.DreamPuppy.gotoAndPlay("startwalk");
_global.markonetime = setInterval(markone,500);
