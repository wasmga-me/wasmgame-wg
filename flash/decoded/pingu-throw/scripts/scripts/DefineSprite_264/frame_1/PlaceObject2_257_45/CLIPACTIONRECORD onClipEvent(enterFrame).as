onClipEvent(enterFrame){
   if(aktiv and bereit)
   {
      yspeed += 0.5;
      _Y = _Y + yspeed;
      if(_Y > _parent.yeti._y)
      {
         if(_root.snd and yspeed > 2)
         {
            _parent.flutsch.setVolume(yspeed * 4);
            _parent.flutsch.start();
         }
         if(yspeed < 17)
         {
            yspeed *= -0.5;
            xspeed *= 0.8;
            _parent.spurtemp++;
            _parent.spur.duplicateMovieClip("spur" + _parent.spurtemp,100 + _parent.spurtemp);
            _parent["spur" + _parent.spurtemp]._x = _X;
            _parent["spur" + _parent.spurtemp]._y = _Y;
         }
         else
         {
            xspeed = 0;
            yspeed = 0;
            _rotation = 0;
            gotoAndStop("steck");
            play();
            act = "steck";
            if(_root.snd)
            {
               _parent.steck.setVolume(50);
               _parent.steck.start();
            }
         }
         _Y = _parent.yeti._y;
         if(Math.abs(xspeed) < 0.1)
         {
            if(act != "steck")
            {
               act = "landok";
               gotoAndStop("landok");
               play();
            }
            xspeed = 0;
            yspeed = 0;
            _parent.weitenmessung.aktiv = true;
            _parent.weitenmessung.weite = int(_parent.schlagx - _X) / 10;
            if(_parent.weitenmessung.weite > _root.top)
            {
               _root.top = _parent.weitenmessung.weite;
            }
            aktiv = false;
            if(_parent.yeti._currentframe > 1)
            {
               _parent.yeti.play();
            }
         }
      }
      _X = _X + xspeed;
      if(_X < 150)
      {
         _parent._x -= xspeed;
      }
   }
   if(act == "fly")
   {
      _rotation = yspeed * -4;
   }
}
