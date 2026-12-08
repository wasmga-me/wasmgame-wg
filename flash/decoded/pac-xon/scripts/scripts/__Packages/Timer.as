class Timer extends MovieClip
{
   var bTime;
   var itsTime;
   var my_date;
   function Timer()
   {
      super();
   }
   function ReSet()
   {
      this.my_date = new Date();
      this.bTime = this.my_date.getTime();
   }
   function Heart()
   {
      var _loc3_;
      var _loc2_;
      this.my_date = new Date();
      _loc3_ = this.my_date.getTime();
      _loc3_ -= this.bTime;
      _loc2_ = int(_loc3_ / 1000);
      this.itsTime = _loc2_ <= 10 ? "0" + _loc2_ : String(_loc2_);
      _loc3_ %= 1000;
      _loc2_ = int(_loc3_ / 60000);
      this.itsTime = (_loc2_ <= 10 ? "0" + _loc2_ : String(_loc2_)) + ":" + this.itsTime;
      _loc3_ %= 60000;
      _loc2_ = int(_loc3_ / 3600000);
      this.itsTime = (_loc2_ <= 10 ? "0" + _loc2_ : String(_loc2_)) + ":" + this.itsTime;
   }
}
