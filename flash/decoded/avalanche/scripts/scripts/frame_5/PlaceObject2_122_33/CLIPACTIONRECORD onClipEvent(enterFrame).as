onClipEvent(enterFrame){
   if(_global.gpause != true)
   {
      if(_Y > _root.char._y - 50)
      {
         if(_global.difficulty == 3)
         {
            if(starttimer > 100)
            {
               _Y = _Y - 1.5;
            }
            else
            {
               starttimer++;
            }
         }
         else if(_global.difficulty == 2)
         {
            if(starttimer > 100)
            {
               _Y = _Y - 1.2;
            }
            else
            {
               starttimer++;
            }
         }
         else if(_global.difficulty == 1)
         {
            if(starttimer > 100)
            {
               _Y = _Y - 0.7;
            }
            else
            {
               starttimer++;
            }
         }
         else
         {
            _Y = _Y - 0.5;
         }
      }
      if(this.hitTest(_root.char._x,_root.char._y + _root.char._height / 4,true))
      {
         _root.char.dead = true;
      }
      if(_root.char._y > _root.gd._y - _root.gd._height)
      {
         lavay = _root.char._y;
      }
      if(_root.char._y <= _root.gd._y - _root.gd._height)
      {
         lavay = _root.gd._y - _root.gd._height;
      }
      if(_global.difficulty == 2 or _global.difficulty == 3)
      {
         if(starttimer > 100)
         {
            if(_Y > lavay + 550)
            {
               _Y = lavay + 550;
            }
         }
      }
      else if(_global.difficulty == 1)
      {
         if(starttimer > 100)
         {
            if(_Y > lavay + 600)
            {
               _Y = lavay + 600;
            }
         }
      }
      else if(_Y > lavay + 800)
      {
         _Y = lavay + 800;
      }
   }
}
