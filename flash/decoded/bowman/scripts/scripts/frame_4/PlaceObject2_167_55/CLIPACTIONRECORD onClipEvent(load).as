onClipEvent(load){
   this.nextFrame();
   if(_root.wind == 0)
   {
      this._x = 800 + Math.random() * 2000;
   }
   else
   {
      this._x = 800 + Math.random() * 1000;
   }
   _root.hitoatari2._x = this._x;
   _root.haikei._x = this._x;
   _root.hitresult = _root.hito2._x - _root.hito._x;
   maxpow = _root.hitresult / 70;
   if(_root.wall)
   {
      if(_root.wind == 0)
      {
         _root.mato._yscale = (Math.random() * 400 + 200) * -1;
      }
      else
      {
         _root.mato._yscale = (Math.random() * 150 + 150) * -1;
      }
   }
   else
   {
      _root.mato._yscale = 0;
   }
   _root.mato._x = (this._x + 200) / 2;
   _root.taiyou._x = (this._x + 200) / 2;
   drag = false;
}
