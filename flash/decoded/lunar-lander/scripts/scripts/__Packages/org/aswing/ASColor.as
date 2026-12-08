class org.aswing.ASColor
{
   var alpha;
   var rgb;
   static var FACTOR = 0.7;
   static var white = new org.aswing.ASColor(16777215);
   static var lightGray = new org.aswing.ASColor(12632256);
   static var gray = new org.aswing.ASColor(8421504);
   static var darkGray = new org.aswing.ASColor(4210752);
   static var black = new org.aswing.ASColor(0);
   static var red = new org.aswing.ASColor(16711680);
   static var pink = new org.aswing.ASColor(16756655);
   static var orange = new org.aswing.ASColor(16762880);
   static var haloOrange = new org.aswing.ASColor(16761344);
   static var yellow = new org.aswing.ASColor(16776960);
   static var green = new org.aswing.ASColor(65280);
   static var haloGreen = new org.aswing.ASColor(8453965);
   static var magenta = new org.aswing.ASColor(16711935);
   static var cyan = new org.aswing.ASColor(65535);
   static var blue = new org.aswing.ASColor(255);
   static var haloBlue = new org.aswing.ASColor(2881013);
   function ASColor(color, alpha)
   {
      this.setRGB(color);
      this.setAlpha(alpha);
   }
   function setRGB(rgb)
   {
      if(rgb == null)
      {
         this.rgb = black.getRGB();
      }
      else
      {
         this.rgb = rgb;
      }
   }
   function setAlpha(alpha)
   {
      if(alpha == null)
      {
         this.alpha = 100;
      }
      else
      {
         this.alpha = Math.min(100,Math.max(0,alpha));
      }
   }
   function getAlpha()
   {
      return this.alpha;
   }
   function getRGB()
   {
      return this.rgb;
   }
   function getRed()
   {
      return (this.rgb & 0xFF0000) >> 16;
   }
   function getGreen()
   {
      return (this.rgb & 0xFF00) >> 8;
   }
   function getBlue()
   {
      return this.rgb & 0xFF;
   }
   function darker(factor)
   {
      if(factor == undefined)
      {
         factor = FACTOR;
      }
      var _loc4_ = this.getRed();
      var _loc5_ = this.getGreen();
      var _loc3_ = this.getBlue();
      return getASColor(_loc4_ * factor,_loc5_ * factor,_loc3_ * factor,this.alpha);
   }
   function brighter(factor)
   {
      if(factor == undefined)
      {
         factor = FACTOR;
      }
      var _loc4_ = this.getRed();
      var _loc5_ = this.getGreen();
      var _loc3_ = this.getBlue();
      var _loc2_ = Math.floor(1 / (1 - factor));
      if(_loc4_ == 0 && _loc5_ == 0 && _loc3_ == 0)
      {
         return getASColor(_loc2_,_loc2_,_loc2_,this.alpha);
      }
      if(_loc4_ > 0 && _loc4_ < _loc2_)
      {
         _loc4_ = _loc2_;
      }
      if(_loc5_ > 0 && _loc5_ < _loc2_)
      {
         _loc5_ = _loc2_;
      }
      if(_loc3_ > 0 && _loc3_ < _loc2_)
      {
         _loc3_ = _loc2_;
      }
      return getASColor(_loc4_ / factor,_loc5_ / factor,_loc3_ / factor,this.alpha);
   }
   static function getASColor(r, g, b, a)
   {
      return new org.aswing.ASColor(getRGBWith(r,g,b),a);
   }
   static function getRGBWith(rr, gg, bb)
   {
      var _loc2_ = Math.round(rr);
      var _loc3_ = Math.round(gg);
      var _loc1_ = Math.round(bb);
      if(_loc2_ < 0)
      {
         _loc2_ = 0;
      }
      else if(_loc2_ > 255)
      {
         _loc2_ = 255;
      }
      if(_loc3_ < 0)
      {
         _loc3_ = 0;
      }
      else if(_loc3_ > 255)
      {
         _loc3_ = 255;
      }
      if(_loc1_ < 0)
      {
         _loc1_ = 0;
      }
      else if(_loc1_ > 255)
      {
         _loc1_ = 255;
      }
      var _loc4_ = (_loc2_ << 16) + (_loc3_ << 8) + _loc1_;
      return _loc4_;
   }
   function toString()
   {
      return "ASColor(rgb:" + this.rgb.toString(16) + ", alpha:" + this.alpha + ")";
   }
   function equals(o)
   {
      var _loc2_ = org.aswing.ASColor(o);
      if(_loc2_ != null)
      {
         return _loc2_.alpha === this.alpha && _loc2_.rgb === this.rgb;
      }
      return false;
   }
   static function get WHITE()
   {
      return white;
   }
   static function get LIGHT_GRAY()
   {
      return lightGray;
   }
   static function get GRAY()
   {
      return gray;
   }
   static function get DARK_GRAY()
   {
      return darkGray;
   }
   static function get BLACK()
   {
      return black;
   }
   static function get RED()
   {
      return red;
   }
   static function get PINK()
   {
      return pink;
   }
   static function get ORANGE()
   {
      return orange;
   }
   static function get HALO_ORANGE()
   {
      return haloOrange;
   }
   static function get YELLOW()
   {
      return yellow;
   }
   static function get GREEN()
   {
      return green;
   }
   static function get HALO_GREEN()
   {
      return haloGreen;
   }
   static function get MAGENTA()
   {
      return magenta;
   }
   static function get CYAN()
   {
      return cyan;
   }
   static function get BLUE()
   {
      return blue;
   }
   static function get HALO_BLUE()
   {
      return haloBlue;
   }
}
