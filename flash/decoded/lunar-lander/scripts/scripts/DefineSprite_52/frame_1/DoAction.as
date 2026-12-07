function update(fuel)
{
   fuel = _root.myLander.remainingFuel;
   if(fuel == 0 && someFuelLeft)
   {
      this.someFuelLeft = false;
      _root.thrust_sound.stop();
   }
   var _loc3_ = fuel / fuelMax;
   if(_loc3_ > 0.1)
   {
      this.greenBar_mc._visible = true;
      this.redBar_mc._visible = false;
      this.greenBar_mc._yscale = 100 * _loc3_;
   }
   else
   {
      this.greenBar_mc._visible = false;
      this.redBar_mc._visible = true;
      this.redBar_mc._yscale = 100 * _loc3_;
   }
   this.fuel_txt.text = String(Math.round(fuel));
}
var fuelMax = _root.myLander.getFuelInitial();
var someFuelLeft = true;
