class edu.colorado.phet.flashcommon.AboutDialog extends edu.colorado.phet.flashcommon.CommonDialog
{
   var agreementButton;
   var common;
   var creditsButton;
   var displayMe;
   var manualClose;
   var okButton;
   var tabHandler;
   var window;
   function AboutDialog()
   {
      super("about",_level0.common.strings["get"]("AboutSim","About {0}",[_level0.common.getSimTitle()]));
      this.window.getContentPane().setLayout(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      var _loc3_ = "";
      _loc3_ += "<b>PhET Interactive Simulations</b>\n";
      _loc3_ += "Copyright © 2004-2011 University of Colorado.\n";
      _loc3_ += "Some rights reserved.\n";
      _loc3_ += "Visit <a href=\'asfunction:_level0.common.openExternalLink,http://" + edu.colorado.phet.flashcommon.FlashCommon.getMainServer() + "\'>http://" + edu.colorado.phet.flashcommon.FlashCommon.getMainServer() + "</a>\n\n";
      _loc3_ += "<b><font size=\'16\'>" + this.common.getSimTitle() + "</font></b>\n";
      _loc3_ += this.common.strings["get"]("Version","Version") + ": " + this.common.getFullVersionString() + "\n";
      _loc3_ += this.common.strings["get"]("BuildDate","Build Date") + ": " + edu.colorado.phet.flashcommon.FlashCommon.dateString(edu.colorado.phet.flashcommon.FlashCommon.dateOfSeconds(this.common.getVersionTimestamp())) + "\n";
      if(this.common.getDistributionTag() != null || this.common.getSimName() == "flash-common-strings")
      {
         _loc3_ += this.common.strings["get"]("Distribution","Distribution") + ": " + String(this.common.getDistributionTag()) + "\n";
      }
      _loc3_ += "\n";
      _loc3_ += this.common.strings["get"]("FlashVersion","Flash Version") + ": " + System.capabilities.version + "\n";
      _loc3_ += this.common.strings["get"]("OSVersion","OS Version") + ": " + System.capabilities.os + "\n";
      var _loc4_ = new org.aswing.JTextArea(_loc3_);
      _loc4_.setHtml(true);
      _loc4_.setEditable(false);
      _loc4_.setCSS(edu.colorado.phet.flashcommon.FlashCommon.LINK_STYLE_SHEET);
      _loc4_.setBorder(new org.aswing.border.EmptyBorder(null,new org.aswing.Insets(5,5,5,5)));
      _loc4_.setBackground(this.common.backgroundColor);
      _loc4_.setWidth(250);
      this.window.getContentPane().append(_loc4_);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      var _loc5_ = new org.aswing.JPanel(new org.aswing.FlowLayout());
      _loc3_ = this.common.strings["get"]("SoftwareAgreement","Software Agreement");
      if(this.common.getLocale() == "ar")
      {
         _loc3_ = "..." + _loc3_;
      }
      else
      {
         _loc3_ += "...";
      }
      this.agreementButton = new org.aswing.JButton(_loc3_);
      this.agreementButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.agreementClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.agreementButton,_loc5_);
      _loc3_ = this.common.strings["get"]("Credits","Credits");
      if(this.common.getLocale() == "ar")
      {
         _loc3_ = "..." + _loc3_;
      }
      else
      {
         _loc3_ += "...";
      }
      this.creditsButton = new org.aswing.JButton(_loc3_);
      this.creditsButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.creditsClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.creditsButton,_loc5_);
      this.okButton = new org.aswing.JButton(this.common.strings["get"]("OK","OK"));
      this.okButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.okClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.okButton,_loc5_);
      var _loc6_ = new org.aswing.JPanel(new org.aswing.CenterLayout());
      _loc6_.append(_loc5_);
      this.window.getContentPane().append(_loc6_);
      this.displayMe();
   }
   function setupTabHandler()
   {
      this.tabHandler.addAsWingButton(this.agreementButton);
      this.tabHandler.addAsWingButton(this.creditsButton);
      this.tabHandler.addAsWingButton(this.okButton);
   }
   function agreementClicked(src)
   {
      edu.colorado.phet.flashcommon.CommonDialog.openAgreementDialog();
   }
   function okClicked(src)
   {
      this.manualClose();
   }
   function creditsClicked(src)
   {
      edu.colorado.phet.flashcommon.CommonDialog.openCreditsDialog();
   }
}
