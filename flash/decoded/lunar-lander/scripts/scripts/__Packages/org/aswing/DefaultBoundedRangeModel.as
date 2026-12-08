class org.aswing.DefaultBoundedRangeModel extends org.aswing.EventDispatcher implements org.aswing.BoundedRangeModel
{
   var addEventListener;
   var createEventObj;
   var dispatchEvent;
   var extent;
   var isAdjusting;
   var max;
   var min;
   var value;
   function DefaultBoundedRangeModel(value, extent, min, max)
   {
      super();
      if(value == undefined)
      {
         value = 0;
      }
      if(extent == undefined)
      {
         extent = 0;
      }
      if(min == undefined)
      {
         min = 0;
      }
      if(max == undefined)
      {
         max = 100;
      }
      this.isAdjusting = false;
      if(!(max >= min && value >= min && value + extent >= value && value + extent <= max))
      {
         trace("invalid range properties when construct ort.aswing.DefaultBoundedRangeModel");
         throw new Error("invalid range properties");
      }
      this.value = value;
      this.extent = extent;
      this.min = min;
      this.max = max;
   }
   function getValue()
   {
      return this.value;
   }
   function getExtent()
   {
      return this.extent;
   }
   function getMinimum()
   {
      return this.min;
   }
   function getMaximum()
   {
      return this.max;
   }
   function setValue(n)
   {
      n = Math.min(n,this.max - this.extent);
      var _loc2_ = Math.max(n,this.min);
      this.setRangeProperties(_loc2_,this.extent,this.min,this.max,this.isAdjusting);
   }
   function setExtent(n)
   {
      var _loc2_ = Math.max(0,n);
      if(this.value + _loc2_ > this.max)
      {
         _loc2_ = this.max - this.value;
      }
      this.setRangeProperties(this.value,_loc2_,this.min,this.max,this.isAdjusting);
   }
   function setMinimum(n)
   {
      var _loc3_ = Math.max(n,this.max);
      var _loc2_ = Math.max(n,this.value);
      var _loc4_ = Math.min(_loc3_ - _loc2_,this.extent);
      this.setRangeProperties(_loc2_,_loc4_,n,_loc3_,this.isAdjusting);
   }
   function setMaximum(n)
   {
      var _loc4_ = Math.min(n,this.min);
      var _loc2_ = Math.min(n - _loc4_,this.extent);
      var _loc5_ = Math.min(n - _loc2_,this.value);
      this.setRangeProperties(_loc5_,_loc2_,_loc4_,n,this.isAdjusting);
   }
   function setValueIsAdjusting(b)
   {
      this.setRangeProperties(this.value,this.extent,this.min,this.max,b);
   }
   function getValueIsAdjusting()
   {
      return this.isAdjusting;
   }
   function setRangeProperties(newValue, newExtent, newMin, newMax, adjusting)
   {
      if(newMin > newMax)
      {
         newMin = newMax;
      }
      if(newValue > newMax)
      {
         newMax = newValue;
      }
      if(newValue < newMin)
      {
         newMin = newValue;
      }
      if(newExtent + newValue > newMax)
      {
         newExtent = newMax - newValue;
      }
      if(newExtent < 0)
      {
         newExtent = 0;
      }
      var _loc6_ = newValue != this.value || newExtent != this.extent || newMin != this.min || newMax != this.max || adjusting != this.isAdjusting;
      if(_loc6_)
      {
         this.value = newValue;
         this.extent = newExtent;
         this.min = newMin;
         this.max = newMax;
         this.isAdjusting = adjusting;
         this.fireStateChanged();
      }
   }
   function addChangeListener(func, obj)
   {
      return this.addEventListener(org.aswing.Component.ON_STATE_CHANGED,func,obj);
   }
   function fireStateChanged()
   {
      this.dispatchEvent(this.createEventObj(org.aswing.Component.ON_STATE_CHANGED));
   }
   function toString()
   {
      var _loc2_ = "value=" + this.getValue() + ", " + "extent=" + this.getExtent() + ", " + "min=" + this.getMinimum() + ", " + "max=" + this.getMaximum() + ", " + "adj=" + this.getValueIsAdjusting();
      return "org.aswing.DefaultBoundedRangeModel[" + _loc2_ + "]";
   }
}
