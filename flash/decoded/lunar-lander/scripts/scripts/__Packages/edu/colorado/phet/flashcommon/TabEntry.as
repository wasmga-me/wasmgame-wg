class edu.colorado.phet.flashcommon.TabEntry
{
   var buttonlike;
   var control;
   var highlight;
   var highlightObject;
   var keys;
   var keyups;
   var manualBounds;
   var highlightWidth = 2;
   var highlightInset = 1;
   var highlightColor = 255;
   function TabEntry(obj, high, highobj)
   {
      this.control = obj;
      this.highlight = high;
      this.highlightObject = highobj;
      if(this.highlight == undefined)
      {
         this.highlight = edu.colorado.phet.flashcommon.TabHandler.HIGHLIGHT_GLOBAL;
      }
      this.keys = new Object();
      this.buttonlike = false;
   }
   static function createASwingEntry(obj)
   {
      return new edu.colorado.phet.flashcommon.TabEntry(obj.trigger_mc,edu.colorado.phet.flashcommon.TabHandler.HIGHLIGHT_LOCAL,obj.root_mc);
   }
   function getHighlightObject()
   {
      if(this.highlightObject)
      {
         return this.highlightObject;
      }
      return this.control;
   }
   function onKeyDown(keyCode)
   {
      var _loc2_ = this.keys[keyCode];
      if(_loc2_ != undefined)
      {
         _loc2_();
      }
      if(this.buttonlike && (keyCode == 32 || keyCode == 13))
      {
         this.control.onPress();
      }
   }
   function onKeyUp(keyCode)
   {
      var _loc2_ = this.keyups[keyCode];
      if(_loc2_ != undefined)
      {
         _loc2_();
      }
      if(this.buttonlike && (keyCode == 32 || keyCode == 13))
      {
         this.control.onRelease();
      }
   }
   function drawHighlights(high, bounds)
   {
      var _loc3_ = bounds.xMin + this.highlightInset;
      var _loc5_ = bounds.xMax - this.highlightInset;
      var _loc4_ = bounds.yMin + this.highlightInset;
      var _loc6_ = bounds.yMax - this.highlightInset;
      if(this.manualBounds)
      {
         _loc3_ = this.manualBounds.left;
         _loc5_ = this.manualBounds.right;
         _loc4_ = this.manualBounds.top;
         _loc6_ = this.manualBounds.bottom;
      }
      high.lineStyle(this.highlightWidth,this.highlightColor);
      high.moveTo(_loc3_,_loc4_);
      high.lineTo(_loc5_,_loc4_);
      high.lineTo(_loc5_,_loc6_);
      high.lineTo(_loc3_,_loc6_);
      high.lineTo(_loc3_,_loc4_);
   }
   function toString()
   {
      var _loc2_ = "";
      _loc2_ += "\tTabEntry\n";
      _loc2_ += "\t\t" + String(this.control) + "\n";
      _loc2_ += "\t\t" + (this.highlight != edu.colorado.phet.flashcommon.TabHandler.HIGHLIGHT_NONE ? (this.highlight != edu.colorado.phet.flashcommon.TabHandler.HIGHLIGHT_GLOBAL ? "local highlight" : "global highlight") : "no highlight") + "\n";
      _loc2_ += "\t\t";
      for(var _loc3_ in this.keys)
      {
         _loc2_ += _loc3_ + " ";
      }
      _loc2_ += "\n";
      _loc2_ += "\t\tbuttonlike: " + String(this.buttonlike) + "\n";
      return _loc2_;
   }
}
