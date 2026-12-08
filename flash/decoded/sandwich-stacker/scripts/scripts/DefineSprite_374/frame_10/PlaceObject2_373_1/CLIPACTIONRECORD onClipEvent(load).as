onClipEvent(load){
   if(_parent._parent.v.fallNumber - 100 >= _parent._parent.v.RandomBread && _parent._parent.v.sandwichHeight > 3)
   {
      _parent.RandomElement = _parent._parent.v.breadSlice;
      _parent._parent.v.RandomBread += _parent._parent.v.RandomBread;
      _parent._parent.toaster.play();
      _parent._y = -30 * _parent._parent.v.speedDown;
      _parent._parent.controler.intervFallObj += 1500;
   }
   else
   {
      do
      {
         _parent.RandomElement = random(16) + 1;
      }
      while(_parent.RandomElement == 1 or _parent._parent.v.lastFallenElement == _parent.RandomElement);
      if(_parent.RandomElement < 12)
      {
         _parent._parent.v.lastFallenElement = _parent.RandomElement;
      }
   }
   this.gotoAndStop(_parent.RandomElement);
}
