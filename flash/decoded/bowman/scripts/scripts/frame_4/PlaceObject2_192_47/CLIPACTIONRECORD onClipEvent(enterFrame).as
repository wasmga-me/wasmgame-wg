onClipEvent(enterFrame){
   if(thi > 0)
   {
      thi++;
      if(thi == 150)
      {
         this.play();
      }
      if(thi == 250)
      {
         _root._x = 0;
         _root._y = 0;
         _root._xscale = 100;
         _root._yscale = 100;
         _root.gotoAndStop(1);
      }
   }
   else if(_root.hitoHP <= 0)
   {
      thi = 1;
      this._x = _root.hito2._x;
      this.gotoAndStop(21);
   }
   else if(_root.hito2HP <= 0)
   {
      thi = 1;
   }
}
