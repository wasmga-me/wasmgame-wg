class org.aswing.JScrollBar extends org.aswing.Container
{
   var addEventListener;
   var blockIncrement;
   var children;
   var createEventObj;
   var dispatchEvent;
   var isEnabled;
   var model;
   var modelListener;
   var orientation;
   var repaint;
   var revalidate;
   var ui;
   var unitIncrement;
   static var HORIZONTAL = org.aswing.ASWingConstants.HORIZONTAL;
   static var VERTICAL = org.aswing.ASWingConstants.VERTICAL;
   static var ON_ADJUSTMENT_VALUE_CHANGED = "onAdjustmentValueChanged";
   function JScrollBar(orientation, value, extent, min, max)
   {
      super();
      if(value == undefined)
      {
         value = 0;
      }
      if(extent == undefined)
      {
         extent = 10;
      }
      if(min == undefined)
      {
         min = 0;
      }
      if(max == undefined)
      {
         max = 100;
      }
      if(orientation == undefined)
      {
         orientation = VERTICAL;
      }
      this.unitIncrement = 1;
      this.blockIncrement = extent != 0 ? extent : 10;
      this.setOrientation(orientation);
      this.model = new org.aswing.DefaultBoundedRangeModel(value,extent,min,max);
      this.addListenerToModel();
      this.updateUI();
   }
   function setUI(ui)
   {
      super.setUI(ui);
   }
   function getUI()
   {
      return org.aswing.plaf.ScrollBarUI(this.ui);
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.ScrollBarUI(org.aswing.UIManager.getUI(this)));
   }
   function getUIClassID()
   {
      return "ScrollBarUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.asw.ASWingScrollBarUI;
   }
   function getOrientation()
   {
      return this.orientation;
   }
   function setOrientation(orientation)
   {
      var _loc2_ = this.orientation;
      this.orientation = orientation;
      if(orientation != _loc2_)
      {
         this.revalidate();
      }
   }
   function getModel()
   {
      return this.model;
   }
   function setModel(newModel)
   {
      var _loc2_ = this.model;
      if(this.model != null)
      {
         this.model.removeEventListener(this.modelListener);
      }
      this.model = newModel;
      if(this.model != null)
      {
         this.addListenerToModel();
      }
   }
   function addListenerToModel()
   {
      this.modelListener = this.model.addChangeListener(this.__onModelStateChanged,this);
   }
   function __onModelStateChanged(event)
   {
      this.fireAdjustmentValueChanged();
   }
   function setUnitIncrement(unitIncrement)
   {
      this.unitIncrement = unitIncrement;
   }
   function getUnitIncrement()
   {
      return this.unitIncrement;
   }
   function setBlockIncrement(blockIncrement)
   {
      this.blockIncrement = blockIncrement;
   }
   function getBlockIncrement()
   {
      return this.blockIncrement;
   }
   function getValue()
   {
      return this.getModel().getValue();
   }
   function setValue(value)
   {
      var _loc2_ = this.getModel();
      _loc2_.setValue(value);
   }
   function getVisibleAmount()
   {
      return this.getModel().getExtent();
   }
   function setVisibleAmount(extent)
   {
      this.getModel().setExtent(extent);
   }
   function getMinimum()
   {
      return this.getModel().getMinimum();
   }
   function setMinimum(minimum)
   {
      this.getModel().setMinimum(minimum);
   }
   function getMaximum()
   {
      return this.getModel().getMaximum();
   }
   function setMaximum(maximum)
   {
      this.getModel().setMaximum(maximum);
   }
   function getValueIsAdjusting()
   {
      return this.getModel().getValueIsAdjusting();
   }
   function setValueIsAdjusting(b)
   {
      var _loc2_ = this.getModel();
      _loc2_.setValueIsAdjusting(b);
   }
   function setValues(newValue, newExtent, newMin, newMax)
   {
      var _loc2_ = this.getModel();
      _loc2_.setRangeProperties(newValue,newExtent,newMin,newMax,_loc2_.getValueIsAdjusting());
   }
   function addAdjustmentListener(func, obj)
   {
      return this.addEventListener(ON_ADJUSTMENT_VALUE_CHANGED,func,obj);
   }
   function fireAdjustmentValueChanged()
   {
      this.dispatchEvent(this.createEventObj(ON_ADJUSTMENT_VALUE_CHANGED));
   }
   function setEnabled(b)
   {
      if(b != this.isEnabled())
      {
         this.repaint();
      }
      super.setEnabled(b);
      var _loc3_ = 0;
      while(_loc3_ < this.children.length)
      {
         this.children[_loc3_].setEnabled(b);
         _loc3_ = _loc3_ + 1;
      }
   }
}
