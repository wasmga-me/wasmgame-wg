function IE()
{
   var i;
   var c;
   i = 1;
   while(10 >= i)
   {
      c = new Color("e" + i + "._l");
      c.setRGB(_parent.vDColorD);
      delete c;
      c = new Color("e" + i + "._l1");
      c.setRGB(_parent.vDColorD);
      delete c;
      c = new Color("e" + i + "._r");
      c.setRGB(_parent.vDColorL);
      delete c;
      c = new Color("e" + i + "._r1");
      c.setRGB(_parent.vDColorL);
      delete c;
      c = new Color("e" + i + "._t");
      c.setRGB(_parent.vDColorD);
      delete c;
      c = new Color("e" + i + "._b");
      c.setRGB(_parent.vDColorL);
      delete c;
      i++;
   }
   i = 1;
   while(10 >= i)
   {
      eval("e" + i).N = _parent.TOPN[i - 1 + (_parent.vLevel - 1) * 10];
      if(_parent.TOPS[i - 1 + (_parent.vLevel - 1) * 10])
      {
         eval("e" + i).S = _parent.TOPS[i - 1 + (_parent.vLevel - 1) * 10];
      }
      else
      {
         eval("e" + i).S = "";
      }
      i++;
   }
}
trace("_parent._height=" + _root._height + " _parent._width=" + _root._width);
this._x = (_root._width - this._width) / 2;
this._y = (_root._height - this._height) / 2;
_H.gotoAndStop(_parent.vLevel);
_parent.SetWCO(F);
_parent.SetWRectC(b1);
IE();
