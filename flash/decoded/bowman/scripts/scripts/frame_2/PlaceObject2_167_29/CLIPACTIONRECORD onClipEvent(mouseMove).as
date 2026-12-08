onClipEvent(mouseMove){
   if(drag)
   {
      xmo = (_root._xmouse - _root.sign._x) * (_root._xscale / 100);
      ymo = (_root._ymouse - _root.sign._y) * (_root._xscale / 100);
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
   }
}
