onClipEvent(enterFrame){
   if(_root.turn == 2 && _root.hitoHP > 0 && _root.hito2HP > 0 && drag == false && wait-- < 0)
   {
      drag = true;
      this.yumi.gotoAndStop(2);
      xzero = _root.sign._x;
      yzero = _root.sign._y;
      _root.sign._x -= _root.sign._width * (_root._xscale / 100);
      comx = xzero;
      comy = yzero;
      if(_root.hitresult == "wall" || maxpow == 24 && _root.hitresult > 10)
      {
         yakakudo += Math.random() - _root.mato._yscale / 300;
      }
      addcomx = 9 - yakakudo + Math.random() - 0.5;
      addcomy = 3 + yakakudo + Math.random() - 0.5;
      yakakudo /= 1.2;
      if(_root.hitresult != "wall")
      {
         maxpow += _root.hitresult / 200;
         if(maxpow > 24)
         {
            maxpow = 24;
         }
      }
      _root.gravity = 0.5;
      _root.sign._visible = true;
      nagasa = 3;
      radian = 0;
      muki = true;
   }
   if(drag)
   {
      comx += addcomx;
      comy += addcomy;
      ymo = comy - yzero;
      xmo = comx - xzero;
      radian = Math.atan2(- ymo,- xmo);
      kakudo = radian * 180 / 3.141593;
      this.yumi._rotation = kakudo;
      power = Math.sqrt(ymo * ymo + xmo * xmo) / 10;
      if(power > 25)
      {
         power = 25;
      }
      nagasa = Math.floor(power) + 2;
      this.yumi.gotoAndStop(nagasa);
      if(power > maxpow)
      {
         addcomx /= 2;
         addcomy /= 2;
         okure++;
         if(drag && okure > 20)
         {
            _root.turn = 1;
            drag = false;
            _root.sign._visible = false;
            this.yumi.gotoAndStop(this.yumi._totalframes);
            addx = Math.cos(radian) * power * 1.5;
            addy = Math.sin(radian) * power * 1.5;
            _root.depth++;
            _root.yaba.attachMovie("ya","ya" + _root.depth,_root.depth);
            _root.yaba["ya" + _root.depth]._x = this._x + Math.cos(radian) * 32;
            _root.yaba["ya" + _root.depth]._y = this._y + Math.sin(radian) * 32;
            _root.yaba["ya" + _root.depth].addx = addx;
            _root.yaba["ya" + _root.depth].addy = addy;
            _root.yaba["ya" + _root.depth].mydepth = _root.depth;
            _root.yaba["ya" + _root.depth].com = true;
            okure = 0;
         }
      }
   }
}
