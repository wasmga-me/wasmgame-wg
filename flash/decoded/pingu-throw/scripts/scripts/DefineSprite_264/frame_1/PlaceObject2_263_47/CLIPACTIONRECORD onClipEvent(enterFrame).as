onClipEvent(enterFrame){
   if(aktiv)
   {
      yspeed += 3;
      _X = _parent.ball._x;
      _Y = _Y + yspeed;
      if(_Y > _parent.ball._y)
      {
         _Y = _parent.ball._y;
         yspeed = 0;
         _parent.tsch._x = _X;
         _parent.tsch._y = _Y;
         _parent.tsch._visible = true;
         _parent.steck.start();
         aktiv = false;
      }
   }
}
